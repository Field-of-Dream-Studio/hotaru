use hotaru_core::connection::{HotaruBufRead, HotaruWrite};

use crate::message::body::HttpBody;
use crate::message::meta::HttpMeta;
use crate::protocol::HttpError;
use crate::security::safety::HttpSafety;
use crate::util::date::HttpDate;

pub async fn parse_lazy<R: HotaruBufRead<Error = std::io::Error> + Unpin + Send>(
    stream: &mut R,
    config: &HttpSafety,
    is_request: bool,
    print_raw: bool,
) -> Result<(HttpMeta, HttpBody), HttpError> {
    // Create one BufReader up-front, pass this throughout.
    let mut meta = HttpMeta::from_stream(stream, config, print_raw, is_request).await?;

    let body = HttpBody::read_buffer(stream, &mut meta, config).await?;

    Ok((meta, body))
}

pub async fn send<W: HotaruWrite<Error = std::io::Error> + Unpin + Send>(
    meta: HttpMeta,
    body: HttpBody,
    writer: &mut W,
) -> Result<(), HttpError> {
    send_with_clock(meta, body, writer, HttpDate::now).await
}

async fn send_with_clock<W: HotaruWrite<Error = std::io::Error> + Unpin + Send>(
    mut meta: HttpMeta,
    body: HttpBody,
    writer: &mut W,
    now: fn() -> Option<HttpDate>,
) -> Result<(), HttpError> {
    let bin = body.into_static(&mut meta).await?;
    let encoding = meta.get_encoding()?;
    if meta.start_line.is_response()
        && !(&meta.header)
            .into_iter()
            .any(|(name, _)| name.eq_ignore_ascii_case("date"))
        && let Some(date) = now()
    {
        meta.set_attribute("date", date.to_string());
    }
    let headers = meta.represent();

    writer.write_all(headers.as_bytes()).await?;
    if encoding.transfer().is_chunked() {
        if !bin.is_empty() {
            writer
                .write_all(format!("{:x}\r\n", bin.len()).as_bytes())
                .await?;
            writer.write_all(&bin).await?;
            writer.write_all(b"\r\n").await?;
        }
        writer.write_all(b"0\r\n\r\n").await?;
    } else {
        writer.write_all(&bin).await?;
    }
    writer.flush().await?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use hotaru_io_tokio::TokioIo;
    use tokio::io::BufReader;

    use crate::message::body::BodyError;
    use crate::message::http_value::StatusCode;
    use crate::message::meta::MetaError;
    use crate::message::request::HttpRequest;
    use crate::message::response::{HttpResponse, response_templates};
    use crate::message::start_line::StartLineError;

    use super::*;

    fn fixed_time() -> Option<HttpDate> {
        Some(HttpDate::from_unix_secs(784_111_777))
    }

    fn unexpected_clock_access() -> Option<HttpDate> {
        panic!("this message must not read the clock")
    }

    fn split_wire(wire: &[u8]) -> (&str, &[u8]) {
        let split = wire
            .windows(4)
            .position(|part| part == b"\r\n\r\n")
            .unwrap();
        (
            std::str::from_utf8(&wire[..split]).unwrap(),
            &wire[split + 4..],
        )
    }

    #[tokio::test]
    async fn normal_and_framework_error_responses_get_a_deterministic_date() {
        let responses = [
            response_templates::normal_response(StatusCode::OK, "hello"),
            response_templates::error_response(&StartLineError::Unrecognised.into()),
            response_templates::error_response(&HttpError::NoRoute("/missing".to_string())),
            response_templates::error_response(&BodyError::TooLarge.into()),
            response_templates::error_response(&MetaError::TooManyHeaders.into()),
        ];
        for response in responses {
            let mut writer = TokioIo::new(Vec::new());
            send_with_clock(response.meta, response.body, &mut writer, fixed_time)
                .await
                .unwrap();
            let wire = writer.into_inner();
            let (headers, body) = split_wire(&wire);
            assert_eq!(
                headers
                    .lines()
                    .filter(|line| line.starts_with("date:"))
                    .collect::<Vec<_>>(),
                ["date: Sun, 06 Nov 1994 08:49:37 GMT"]
            );
            assert!(
                headers
                    .lines()
                    .any(|line| line == format!("content-length: {}", body.len()))
            );
        }
    }

    #[tokio::test]
    async fn explicit_dates_are_preserved_without_reading_the_clock() {
        for name in ["date", "Date"] {
            let mut response = response_templates::normal_response(StatusCode::OK, "hello");
            response
                .meta
                .header
                .insert(name.to_string(), "Thu, 01 Jan 1970 00:00:00 GMT".into());
            let mut writer = TokioIo::new(Vec::new());
            send_with_clock(
                response.meta,
                response.body,
                &mut writer,
                unexpected_clock_access,
            )
            .await
            .unwrap();
            let wire = writer.into_inner();
            let (headers, _) = split_wire(&wire);
            let dates: Vec<_> = headers
                .lines()
                .filter_map(|line| line.split_once(':'))
                .filter(|(key, _)| key.eq_ignore_ascii_case("date"))
                .map(|(_, value)| value.trim())
                .collect();
            assert_eq!(dates, ["Thu, 01 Jan 1970 00:00:00 GMT"]);
        }
    }

    #[tokio::test]
    async fn missing_clock_skips_date_and_requests_do_not_read_the_clock() {
        let response = response_templates::normal_response(StatusCode::OK, "hello");
        let mut writer = TokioIo::new(Vec::new());
        send_with_clock(response.meta, response.body, &mut writer, || None)
            .await
            .unwrap();
        let wire = writer.into_inner();
        assert!(!split_wire(&wire).0.contains("date:"));

        let request = HttpRequest::new(HttpRequest::default().meta, HttpBody::Empty);
        let mut writer = TokioIo::new(Vec::new());
        send_with_clock(
            request.meta,
            request.body,
            &mut writer,
            unexpected_clock_access,
        )
        .await
        .unwrap();
        assert!(!split_wire(&writer.into_inner()).0.contains("date:"));
    }

    #[tokio::test]
    async fn chunked_responses_preserve_boundaries_on_a_reused_stream() {
        let mut writer = TokioIo::new(Vec::new());
        for body in [HttpBody::Text("hello".to_string()), HttpBody::Empty] {
            let mut meta = HttpResponse::default().meta;
            meta.set_attribute("transfer-encoding", "chunked");
            meta.set_attribute("content-length", "999");
            meta.set_content_length(999);
            send_with_clock(meta, body, &mut writer, fixed_time)
                .await
                .unwrap();
        }
        let wire = writer.into_inner();
        assert!(!String::from_utf8_lossy(&wire).contains("content-length:"));
        assert!(
            wire.windows(15)
                .any(|part| part == b"5\r\nhello\r\n0\r\n\r\n")
        );
        for capacity in [1, 8192] {
            let mut reader = TokioIo::new(BufReader::with_capacity(
                capacity,
                Cursor::new(wire.clone()),
            ));
            for expected in [b"hello".as_slice(), b"".as_slice()] {
                let response = HttpResponse::parse_lazy(&mut reader, &HttpSafety::default(), false)
                    .await
                    .unwrap();
                let HttpBody::Buffer { data, .. } = response.body else {
                    panic!("expected a buffer")
                };
                assert_eq!(data, expected);
            }
        }
    }

    #[tokio::test]
    async fn failed_compression_does_not_write_headers_or_read_the_clock() {
        let mut meta = HttpResponse::default().meta;
        meta.set_attribute("content-encoding", "compress");
        meta.set_attribute("transfer-encoding", "chunked");
        meta.set_content_length(999);
        let mut writer = TokioIo::new(Vec::new());
        let result = send_with_clock(
            meta,
            HttpBody::Text("hello".to_string()),
            &mut writer,
            unexpected_clock_access,
        )
        .await;
        assert!(matches!(
            result,
            Err(HttpError::Body(BodyError::Compression(_)))
        ));
        assert!(writer.into_inner().is_empty());
    }

    #[cfg(feature = "compression")]
    #[tokio::test]
    async fn compressed_responses_have_correct_framing_and_decode_once() {
        let text = "hello compressed body ".repeat(50);
        for chunked in [false, true] {
            let mut response = response_templates::normal_response(StatusCode::OK, text.clone());
            response.meta.set_attribute("content-encoding", "gzip");
            response.meta.set_attribute("content-length", "999");
            if chunked {
                response.meta.set_attribute("transfer-encoding", "chunked");
            }
            let mut writer = TokioIo::new(Vec::new());
            response.send(&mut writer).await.unwrap();
            let wire = writer.into_inner();
            let mut reader = TokioIo::new(BufReader::new(Cursor::new(wire.clone())));
            let safety = HttpSafety::default();
            let mut response = HttpResponse::parse_lazy(&mut reader, &safety, false)
                .await
                .unwrap();
            let HttpBody::Buffer { data, .. } = &response.body else {
                panic!("expected a buffer")
            };
            assert!(data.starts_with(&[0x1f, 0x8b]));
            if chunked {
                assert_eq!(response.meta.get_content_length().unwrap(), None);
            } else {
                assert_eq!(
                    response.meta.get_content_length().unwrap(),
                    Some(data.len() as u64)
                );
                assert_eq!(split_wire(&wire).1, data);
            }
            let encoded = data.clone();
            let forwarded = HttpResponse::new(HttpResponse::default().meta, response.body.clone());
            let mut forwarded_writer = TokioIo::new(Vec::new());
            forwarded.send(&mut forwarded_writer).await.unwrap();
            let forwarded_wire = forwarded_writer.into_inner();
            let (headers, payload) = split_wire(&forwarded_wire);
            assert!(headers.lines().any(|line| line == "content-encoding: gzip"));
            assert_eq!(payload, encoded);
            response.parse_body(&safety).await.unwrap();
            response.parse_body(&safety).await.unwrap();
            assert!(matches!(response.body, HttpBody::Text(ref decoded) if decoded == &text));
        }
    }
}
