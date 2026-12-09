use akari::Value;

use crate::message::http_value::HttpContentType;
use crate::message::meta::HttpMeta;
use crate::protocol::HttpError;
use crate::util::encoding::HttpEncoding;
use crate::util::form::{MultiForm, UrlEncodedForm};

use super::HttpBody;

impl HttpBody {
    /// Serializes an HTTP body and updates derived body metadata.
    ///
    /// Aggregates errors at this boundary: body-domain failures (`BodyError`),
    /// meta lookups (`MetaError`), and compression I/O (`io::Error`) all flow
    /// out as `HttpError`.
    pub async fn into_static(self, meta: &mut HttpMeta) -> Result<Vec<u8>, HttpError> {
        // Commit derived metadata only after all fallible preparation succeeds.
        let mut prepared = meta.clone();
        let encoding = prepared.get_encoding()?;
        fn serialize_from_json(json: Value) -> Vec<u8> {
            json.into_json().into_bytes()
        }

        fn serialize_from_text(text: String) -> Vec<u8> {
            text.into_bytes()
        }

        fn serialize_from_binary(binary: Vec<u8>) -> Vec<u8> {
            binary
        }

        fn serialize_from_form(form: UrlEncodedForm) -> Vec<u8> {
            form.to_string().into_bytes()
        }

        fn serialize_from_files(files: MultiForm, boundary: &String) -> Vec<u8> {
            files.to_string(boundary).into_bytes()
        }

        let (bin, default_content_type, stored_coding) = match self {
            Self::Text(text) => (
                serialize_from_text(text),
                Some(HttpContentType::TextHtml()),
                None,
            ),
            Self::Binary(binary) => (
                serialize_from_binary(binary),
                Some(HttpContentType::ApplicationOctetStream()),
                None,
            ),
            Self::Json(json) => (
                serialize_from_json(json),
                Some(HttpContentType::ApplicationJson()),
                None,
            ),
            Self::Form(form) => (
                serialize_from_form(form),
                Some(HttpContentType::ApplicationUrlEncodedForm()),
                None,
            ),
            Self::Files(files) => {
                let boundary = if let Some(HttpContentType::Multipart {
                    subtype: _,
                    boundary: Some(boundary),
                }) = prepared.get_content_type()
                {
                    boundary
                } else {
                    "----DefaultBoundary7MA4YWxkTrZu0gW".to_string()
                };

                (
                    serialize_from_files(files, &boundary),
                    Some(HttpContentType::Multipart {
                        subtype: "form-data".to_string(),
                        boundary: Some(boundary),
                    }),
                    None,
                )
            }
            Self::Buffer {
                data,
                content_type,
                content_coding,
            } => (data, Some(content_type), Some(content_coding)),
            Self::Empty | Self::Unparsed => (Vec::new(), None, None),
        };

        let bin = if let Some(content_coding) = stored_coding {
            // Received/prepared buffers already carry their content coding.
            let (transfer_header, _) = encoding.to_headers();
            let content_header =
                (!content_coding.is_identity()).then(|| content_coding.to_header());
            let actual_encoding = HttpEncoding::from_headers(transfer_header, content_header)?;
            prepared.delete_encoding();
            prepared.set_encoding(Some(actual_encoding));
            bin
        } else {
            encoding.content().encode_compressed(bin)?
        };

        prepared.delete_content_length();
        if encoding.transfer().is_identity() {
            prepared.set_content_length(bin.len());
        }
        if prepared.get_content_type().is_none()
            && let Some(content_type) = default_content_type
        {
            prepared.set_content_type(content_type);
        }

        *meta = prepared;
        Ok(bin)
    }

    /// Returns the raw data from a binary HTTP body.
    ///
    /// A non-binary body must first be converted into binary form.
    pub fn raw(self) -> Vec<u8> {
        match self {
            Self::Binary(data) => data,
            _ => Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::util::encoding::HttpEncoding;

    use super::*;

    #[tokio::test]
    async fn serializes_text_and_sets_body_metadata() {
        let mut meta = HttpMeta::default();

        let body = HttpBody::Text("hello".to_string())
            .into_static(&mut meta)
            .await
            .unwrap();

        assert_eq!(body, b"hello");
        assert_eq!(meta.get_content_length().unwrap(), Some(5));
        assert!(matches!(
            meta.get_content_type(),
            Some(HttpContentType::Text { subtype, .. }) if subtype == "html"
        ));
    }

    #[tokio::test]
    async fn returns_content_coding_failure() {
        let mut meta = HttpMeta::default();
        meta.set_encoding(Some(
            HttpEncoding::from_headers(None, Some("compress".to_string())).unwrap(),
        ));

        let result = HttpBody::Text("hello".to_string())
            .into_static(&mut meta)
            .await;

        use crate::message::body::BodyError;
        use crate::util::encoding::CompressionError;
        assert!(matches!(
            result,
            Err(HttpError::Body(BodyError::Compression(
                CompressionError::Unavailable("compress")
            )))
        ));
    }

    #[tokio::test]
    async fn failed_encoding_preserves_all_original_metadata() {
        let mut meta = HttpMeta::default();
        meta.set_attribute("content-length", "999");
        meta.set_attribute("content-encoding", "compress");
        meta.set_attribute("transfer-encoding", "chunked");
        let original = meta.represent();

        assert!(
            HttpBody::Text("hello".to_string())
                .into_static(&mut meta)
                .await
                .is_err()
        );
        assert_eq!(meta.represent(), original);
        assert_eq!(meta.get_content_type(), None);
        assert_eq!(meta.get_content_length().unwrap(), Some(999));
    }

    #[tokio::test]
    async fn prepared_buffers_preserve_their_bytes_and_recorded_coding() {
        let mut meta = HttpMeta::default();
        meta.set_attribute("content-encoding", "gzip");
        meta.set_attribute("content-length", "999");
        let body = HttpBody::Buffer {
            data: b"plain bytes".to_vec(),
            content_type: HttpContentType::TextPlain(),
            content_coding: Default::default(),
        };

        let bytes = body.into_static(&mut meta).await.unwrap();
        assert_eq!(bytes, b"plain bytes");
        assert_eq!(meta.get_content_length().unwrap(), Some(11));
        assert!(meta.get_encoding().unwrap().content().is_identity());
        assert!(!meta.represent().contains("content-encoding:"));
    }

    #[tokio::test]
    async fn unparsed_default_bodies_keep_the_legacy_empty_send_behavior() {
        let mut meta = HttpMeta::default();
        let bytes = HttpBody::Unparsed.into_static(&mut meta).await.unwrap();
        assert!(bytes.is_empty());
        assert_eq!(meta.get_content_length().unwrap(), Some(0));
    }
}
