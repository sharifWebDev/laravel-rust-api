use std::collections::BTreeMap;

use laravel::http::{IntoResponse, Json, Response, StatusCode};
use laravel::pagination::Paginator;
use serde::Serialize;

use crate::enums::Message;

/// The one response envelope used by every endpoint, success or failure:
///
/// ```json
/// {
///   "status_code": 200,
///   "message": "Users retrieved successfully.",
///   "data": { "result": [ ... ], "pagination": { ... } }
/// }
/// ```
///
/// `data.result` carries the payload (`null` when there is none), `data.pagination` is present
/// on lists, and `data.errors` on validation failures. The same status code is also sent as the
/// HTTP status of the response.
#[derive(Serialize)]
pub struct ApiResponse<T: Serialize> {
    status_code: u16,
    message: &'static str,
    data: Data<T>,
}

#[derive(Serialize)]
struct Data<T: Serialize> {
    result: Option<T>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pagination: Option<Pagination>,
    #[serde(skip_serializing_if = "Option::is_none")]
    errors: Option<BTreeMap<String, Vec<String>>>,
}

#[derive(Serialize)]
pub struct Pagination {
    pub current_page: u64,
    pub per_page: u64,
    pub total: u64,
    pub last_page: u64,
    pub has_more_pages: bool,
    pub next_page_url: Option<String>,
    pub prev_page_url: Option<String>,
}

impl<T: Serialize> ApiResponse<T> {
    fn build(status: StatusCode, message: Message, result: Option<T>) -> Self {
        Self {
            status_code: status.as_u16(),
            message: message.text(),
            data: Data { result, pagination: None, errors: None },
        }
    }

    /// `200 OK` carrying `result`.
    pub fn ok(message: Message, result: T) -> Self {
        Self::build(StatusCode::OK, message, Some(result))
    }

    /// `201 Created` carrying `result`.
    pub fn created(message: Message, result: T) -> Self {
        Self::build(StatusCode::CREATED, message, Some(result))
    }
}

impl ApiResponse<()> {
    /// `200 OK` with `data.result = null` (deletes, logout, ...).
    pub fn message(message: Message) -> Self {
        Self::build(StatusCode::OK, message, None)
    }
}

impl<T: Serialize> ApiResponse<Vec<T>> {
    /// `200 OK` with the page's items as `data.result` and the page meta as `data.pagination`.
    pub fn paginated(message: Message, page: Paginator<T>) -> Self {
        let pagination = Pagination {
            current_page: page.current_page(),
            per_page: page.per_page(),
            total: page.total(),
            last_page: page.last_page(),
            has_more_pages: page.has_more_pages(),
            next_page_url: page.next_page_url(),
            prev_page_url: page.previous_page_url(),
        };

        let mut response = Self::build(StatusCode::OK, message, Some(page.into_items()));
        response.data.pagination = Some(pagination);
        response
    }
}

impl ApiResponse<()> {
    /// An error envelope: `data.result = null`, plus field errors for validation failures.
    pub fn failure(status: StatusCode, message: Message, errors: Option<BTreeMap<String, Vec<String>>>) -> Self {
        let mut response = Self::build(status, message, None);
        response.data.errors = errors;
        response
    }
}

impl<T: Serialize> IntoResponse for ApiResponse<T> {
    fn into_response(self) -> Response {
        let status = StatusCode::from_u16(self.status_code).unwrap_or(StatusCode::OK);
        (status, Json(self)).into_response()
    }
}
