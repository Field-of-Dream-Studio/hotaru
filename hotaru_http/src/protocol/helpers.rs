//! Compatibility helpers for the HTTP/1 protocol.

use hotaru_core::protocol::ProtocolError;

use crate::message::http_value::StatusCode;
use crate::message::response::{HttpResponse, response_templates};
use crate::protocol::HttpError;

pub use response_templates::not_found_response;

/// Builds an HTTP error response, accepting the 0.8.6 protocol-error interface.
pub fn error_response_from(error: &dyn ProtocolError) -> HttpResponse {
    if let Some(error) = (error as &dyn std::error::Error).downcast_ref::<HttpError>() {
        return response_templates::error_response(error);
    }

    let response =
        response_templates::error_response(&HttpError::Status(StatusCode::INTERNAL_SERVER_ERROR));
    if error.can_continue() {
        response
    } else {
        response.add_header("connection", "close")
    }
}
