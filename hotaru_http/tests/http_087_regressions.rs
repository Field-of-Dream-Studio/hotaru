use core::any::Any;
use core::fmt;
use core::sync::atomic::{AtomicUsize, Ordering};
use core::time::Duration;

use hotaru_core::{
    app::server::Server,
    executable::{
        ProtocolEntryBuilder,
        def::Endpoint,
        middleware::{AsyncMiddleware, BoxFuture, NextFn},
    },
    extensions::ParamsClone,
    prelude::Arc,
    protocol::ProtocolError,
};
use hotaru_http::{
    DefaultHttpTransport, HTTP,
    body::HttpBody,
    context::{Executable, HttpReqCtx},
    form::{MultiForm, MultiFormFieldError},
    http_value::{HttpContentType, HttpMethod, StatusCode},
    protocol::{HttpError, helpers},
    response::{HttpResponse, response_templates},
    safety::HttpSafety,
};
use hotaru_io_tokio::{TcpStream as HotaruTcpStream, TokioIo};
use hotaru_rt_tokio::TokioRuntime;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt, BufReader},
    net::{TcpListener, TcpStream},
    time::timeout,
};

type TestServer = Server<DefaultHttpTransport, TokioRuntime>;

#[derive(Default)]
struct CountMiddleware(Arc<AtomicUsize>);

impl AsyncMiddleware<HttpReqCtx> for CountMiddleware {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn return_self() -> Self {
        Self::default()
    }

    fn handle<'a>(&self, ctx: HttpReqCtx, next: Box<NextFn<HttpReqCtx>>) -> BoxFuture<HttpReqCtx> {
        let hits = self.0.clone();
        Box::pin(async move {
            hits.fetch_add(1, Ordering::SeqCst);
            next(ctx).await
        })
    }
}

struct Harness {
    app: Arc<TestServer>,
    handler_hits: Arc<AtomicUsize>,
    middleware_hits: Arc<AtomicUsize>,
}

impl Harness {
    fn new(
        protocol_safety: HttpSafety,
        endpoint_safety: Option<HttpSafety>,
        chunked: bool,
    ) -> Self {
        let handler_hits = Arc::new(AtomicUsize::new(0));
        let middleware_hits = Arc::new(AtomicUsize::new(0));
        let hits = handler_hits.clone();
        let app = Server::<DefaultHttpTransport, TokioRuntime>::new()
            .binding("127.0.0.1:0")
            .single_protocol(ProtocolEntryBuilder::new(HTTP::server(protocol_safety)))
            .build();
        let mut config = ParamsClone::default();
        if let Some(safety) = endpoint_safety {
            config.set(safety);
        }
        let endpoint =
            Endpoint::<HTTP>::endpoint("/checked", "checked", move |_ctx: &mut HttpReqCtx| {
                let hits = hits.clone();
                Box::pin(async move {
                    hits.fetch_add(1, Ordering::SeqCst);
                    let response =
                        response_templates::normal_response(StatusCode::OK, "handler ran");
                    if chunked {
                        response
                            .add_header("transfer-encoding", "chunked")
                            .add_header("content-length", "999")
                    } else {
                        response
                    }
                })
            })
            .with_config(config)
            .with_middleware(Arc::new(CountMiddleware(middleware_hits.clone())));
        app.insert(endpoint).expect("test endpoint should bind");
        Self {
            app,
            handler_hits,
            middleware_hits,
        }
    }

    async fn exchange(&self, request: &[u8]) -> Vec<u8> {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let app = self.app.clone();
        let accepted = tokio::spawn(async move {
            let (stream, _) = listener.accept().await.unwrap();
            app.handle_wire(HotaruTcpStream::new(stream));
        });
        let mut client = TcpStream::connect(address).await.unwrap();
        client.write_all(request).await.unwrap();
        let mut wire = Vec::new();
        timeout(Duration::from_secs(2), client.read_to_end(&mut wire))
            .await
            .expect("HTTP exchange should terminate")
            .unwrap();
        accepted.await.unwrap();
        wire
    }
}

fn status(wire: &[u8]) -> u16 {
    String::from_utf8_lossy(wire)
        .split_whitespace()
        .nth(1)
        .unwrap()
        .parse()
        .unwrap()
}

#[tokio::test]
async fn request_validation_runs_before_endpoint_middleware_and_handler() {
    let cases = [
        (
            HttpSafety::default().with_allowed_method(HttpMethod::GET),
            None,
            "POST /checked HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
            405,
        ),
        (
            HttpSafety::default(),
            Some(HttpSafety::default().with_allowed_method(HttpMethod::GET)),
            "POST /checked HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
            405,
        ),
        (
            HttpSafety::default(),
            Some(HttpSafety::default().with_max_body_size(4)),
            "POST /checked HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\nContent-Length: 5\r\n\r\n12345",
            413,
        ),
        (
            HttpSafety::default(),
            Some(HttpSafety::default().with_max_body_size(4)),
            "POST /checked HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\nTransfer-Encoding: chunked\r\n\r\n5\r\n12345\r\n0\r\n\r\n",
            413,
        ),
        (
            HttpSafety::default(),
            Some(
                HttpSafety::default().with_allowed_content_types(vec![HttpContentType::from_str(
                    "application/json",
                )]),
            ),
            "POST /checked HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\nContent-Type: text/plain\r\nContent-Length: 5\r\n\r\nhello",
            415,
        ),
        (
            HttpSafety::default(),
            Some(HttpSafety::default().with_allowed_method(HttpMethod::GET)),
            "GET /checked HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
            200,
        ),
        (
            HttpSafety::default().with_allowed_method(HttpMethod::GET),
            Some(HttpSafety::default().with_allowed_method(HttpMethod::POST)),
            "POST /checked HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
            200,
        ),
        (
            HttpSafety::default(),
            Some(
                HttpSafety::default().with_allowed_content_types(vec![HttpContentType::from_str(
                    "application/json",
                )]),
            ),
            "POST /checked HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\nContent-Type: application/json\r\nContent-Length: 2\r\n\r\n{}",
            200,
        ),
    ];
    for (protocol_safety, endpoint_safety, request, expected) in cases {
        let harness = Harness::new(protocol_safety, endpoint_safety, false);
        let wire = harness.exchange(request.as_bytes()).await;
        assert_eq!(
            status(&wire),
            expected,
            "{}",
            String::from_utf8_lossy(&wire)
        );
        let expected_hits = usize::from(expected == 200);
        assert_eq!(harness.handler_hits.load(Ordering::SeqCst), expected_hits);
        assert_eq!(
            harness.middleware_hits.load(Ordering::SeqCst),
            expected_hits
        );
        assert!(String::from_utf8_lossy(&wire).contains("\r\ndate: "));
    }
}

#[tokio::test]
async fn recoverable_policy_rejection_allows_the_next_request() {
    let harness = Harness::new(
        HttpSafety::default(),
        Some(HttpSafety::default().with_allowed_method(HttpMethod::GET)),
        false,
    );
    let wire = harness
        .exchange(
            concat!(
                "POST /checked HTTP/1.1\r\nHost: localhost\r\nContent-Length: 5\r\n\r\nhello",
                "GET /checked HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n"
            )
            .as_bytes(),
        )
        .await;
    let mut reader = TokioIo::new(BufReader::new(std::io::Cursor::new(wire)));
    let safety = HttpSafety::default();
    let first = HttpResponse::parse_lazy(&mut reader, &safety, false)
        .await
        .unwrap();
    let second = HttpResponse::parse_lazy(&mut reader, &safety, false)
        .await
        .unwrap();
    assert_eq!(
        first.meta.start_line.status_code(),
        StatusCode::METHOD_NOT_ALLOWED
    );
    assert_eq!(second.meta.start_line.status_code(), StatusCode::OK);
    assert_eq!(harness.handler_hits.load(Ordering::SeqCst), 1);
    assert_eq!(harness.middleware_hits.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn real_client_reads_chunked_responses_on_a_reused_connection() {
    let harness = Harness::new(HttpSafety::default(), None, true);
    let wire = harness
        .exchange(
            concat!(
                "GET /checked HTTP/1.1\r\nHost: localhost\r\n\r\n",
                "GET /checked HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n"
            )
            .as_bytes(),
        )
        .await;
    assert!(!String::from_utf8_lossy(&wire).contains("content-length:"));
    let mut reader = TokioIo::new(BufReader::new(std::io::Cursor::new(wire)));
    for _ in 0..2 {
        let response = HttpResponse::parse_lazy(&mut reader, &HttpSafety::default(), false)
            .await
            .unwrap();
        assert_eq!(response.meta.start_line.status_code(), StatusCode::OK);
        assert!(
            matches!(response.body, HttpBody::Buffer { ref data, .. } if data == b"handler ran")
        );
    }
    assert_eq!(harness.handler_hits.load(Ordering::SeqCst), 2);
}

#[derive(Debug)]
struct ForeignProtocolError;

impl fmt::Display for ForeignProtocolError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("foreign protocol failure")
    }
}

impl core::error::Error for ForeignProtocolError {}
impl ProtocolError for ForeignProtocolError {}

#[test]
fn legacy_helper_and_multipart_interfaces_remain_available() {
    let error: &dyn ProtocolError = &HttpError::MethodNotAllowed;
    let response = helpers::error_response_from(error);
    assert_eq!(
        response.meta.start_line.status_code(),
        StatusCode::METHOD_NOT_ALLOWED
    );
    assert_eq!(
        hotaru_http::traits::error_response_from(error)
            .meta
            .start_line
            .status_code(),
        StatusCode::METHOD_NOT_ALLOWED
    );
    let response = helpers::error_response_from(&ForeignProtocolError);
    assert_eq!(
        response.meta.start_line.status_code(),
        StatusCode::INTERNAL_SERVER_ERROR
    );
    assert!(!response.is_keep_alive());
    assert_eq!(
        helpers::not_found_response().meta.start_line.status_code(),
        StatusCode::NOT_FOUND
    );
    let _ = HTTP::server(HttpSafety::default());
    let _ = HTTP::client(HttpSafety::default());
    let form = MultiForm::new();
    assert!(
        form.to_string("legacy-boundary")
            .contains("legacy-boundary")
    );
    let _: Result<&String, MultiFormFieldError> = form.get_text("missing");
    let _: Option<Result<&[u8], MultiFormFieldError>> = form.get_first_file_content("missing");
    let ctx: HttpReqCtx = HttpReqCtx::new_client("localhost".to_string(), HttpSafety::default());
    assert!(matches!(ctx.executable, Executable::Response));
}
