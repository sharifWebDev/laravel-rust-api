//! Turns *every* error - ours, the validator's, the router's, the framework's - into the same
//! [`ApiResponse`] envelope, so clients parse one shape for success and failure alike.

use std::collections::BTreeMap;

use laravel::Error;
use laravel::http::{IntoResponse, Request, Response};
use laravel::validation::InvalidInput;

use crate::enums::Message;
use crate::http::api_response::ApiResponse;
use crate::errors::ApiError;

/// Headers the framework sets on error responses that clients rely on.
const PRESERVED_HEADERS: [&str; 4] = ["retry-after", "x-ratelimit-limit", "x-ratelimit-remaining", "www-authenticate"];

pub fn render(response: Response, error: &Error, _request: &Request) -> Response {
    let status = error.status();

    let (message, field_errors) = if let Some(invalid) = error.downcast_ref::<InvalidInput>() {
        let errors: BTreeMap<String, Vec<String>> =
            invalid.errors().iter().map(|(field, messages)| (field.clone(), messages.clone())).collect();
        (Message::ValidationFailed, Some(errors))
    } else if let Some(api) = error.downcast_ref::<ApiError>() {
        (api.message(), None)
    } else {
        // Server failures never leak internals: they get the generic message.
        (Message::for_status(status), None)
    };

    let mut rendered = ApiResponse::failure(status, message, field_errors).into_response();
    for name in PRESERVED_HEADERS {
        if let Some(value) = response.headers().get(name).and_then(|value| value.to_str().ok()) {
            rendered = rendered.with_header(name, value);
        }
    }
    rendered
}
