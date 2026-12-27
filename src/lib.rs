#![forbid(unsafe_code)]

//! Typed JSON API response and error envelopes for Actix-web.
//!
//! This crate defines two top-level API response types plus drop-in Actix-web
//! extractor error handlers:
//!
//! - [`ApiResponse<T>`] wraps successful JSON payloads in
//!   `{ "success": true, "status": <code>, "data": <T> }`, emits an empty body
//!   for `204 No Content`, and supports custom HTTP response headers.
//! - [`ApiError`] implements [`actix_web::ResponseError`] and serializes errors
//!   to `{ "success": false, "status": <code>, "code": "<CODE>", "message": "..." }`.
//! - [`extractors`] adapts Actix-web JSON, query, and path extractor failures
//!   into the same [`ApiError`] envelope instead of plain-text `400` bodies.
//!
//! Every `500 Internal Server Error` keeps its real diagnostic message and
//! optional error source available server-side (`Display`, `std::error::Error::source`,
//! and optional `tracing`), while redacting the client wire payload to
//! [`INTERNAL_ERROR_MESSAGE`] and stripping `details`.
//!
//! # Quick Example
//!
//! ```rust
//! use actix_web::http::StatusCode;
//! use api_res_error_msg::{ApiError, ApiResponse, ApiResult};
//!
//! fn handler(balance: u32) -> ApiResult<&'static str> {
//!     if balance == 0 {
//!         return Err(ApiError::custom(
//!             StatusCode::PAYMENT_REQUIRED,
//!             "INSUFFICIENT_CREDITS",
//!             "Add credits before you retry.",
//!         ));
//!     }
//!     Ok(ApiResponse::ok("ready"))
//! }
//!
//! assert_eq!(handler(5).expect("ok response").status(), 200);
//! assert_eq!(handler(0).expect_err("error response").status(), 402);
//! ```

mod error;
pub mod extractors;
mod response;

pub use error::{ApiError, ApiErrorBody, ErrorCode, INTERNAL_ERROR_MESSAGE};
pub use response::{ApiResponse, ApiResponseBody, ApiResult};
