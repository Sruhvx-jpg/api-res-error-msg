use actix_web::body::BoxBody;
use actix_web::http::StatusCode;
use actix_web::http::header::{self, HeaderName, HeaderValue};
use actix_web::{HttpRequest, HttpResponse, Responder};
use serde::{Deserialize, Serialize};

use crate::error::ApiError;

/// Convenience result alias for Actix-web handlers returning [`ApiResponse<T>`] or [`ApiError`].
pub type ApiResult<T> = Result<ApiResponse<T>, ApiError>;

/// Serializable JSON wire envelope emitted by [`ApiResponse<T>`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApiResponseBody<T> {
    /// Always `true` for success envelopes.
    pub success: bool,
    /// Numeric HTTP `2xx` status code (for example, `200`, `201`, `202`, or `206`).
    pub status: u16,
    /// Response payload serialized under `"data"`.
    pub data: T,
}

/// Standard JSON API success envelope implementing [`actix_web::Responder`].
///
/// Fields are encapsulated so `success` is always `true` and the HTTP status
/// is always a `2xx` status code. For `204 No Content`, [`Responder::respond_to`]
/// emits an empty HTTP body rather than a JSON payload while preserving any
/// attached response headers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiResponse<T> {
    status: StatusCode,
    data: T,
    headers: Vec<(HeaderName, HeaderValue)>,
}

impl<T> ApiResponse<T> {
    /// Wraps `data` in a `200 OK` JSON envelope.
    #[must_use]
    pub const fn ok(data: T) -> Self {
        Self {
            status: StatusCode::OK,
            data,
            headers: Vec::new(),
        }
    }

    /// Wraps `data` in a `201 Created` JSON envelope.
    #[must_use]
    pub const fn created(data: T) -> Self {
        Self {
            status: StatusCode::CREATED,
            data,
            headers: Vec::new(),
        }
    }

    /// Wraps `data` in a `202 Accepted` JSON envelope.
    #[must_use]
    pub const fn accepted(data: T) -> Self {
        Self {
            status: StatusCode::ACCEPTED,
            data,
            headers: Vec::new(),
        }
    }

    /// Wraps `data` with a custom HTTP `2xx` status code.
    ///
    /// If `status` is not a `2xx` success code, it clamps to `200 OK` so a
    /// success envelope never emits an error status.
    #[must_use]
    pub fn with_status(status: StatusCode, data: T) -> Self {
        let clamped = if status.is_success() {
            status
        } else {
            StatusCode::OK
        };
        Self {
            status: clamped,
            data,
            headers: Vec::new(),
        }
    }

    /// Appends an HTTP response header to be sent with this response.
    #[must_use]
    pub fn with_header(mut self, name: HeaderName, value: HeaderValue) -> Self {
        self.headers.push((name, value));
        self
    }

    /// Appends a `Location` header (commonly paired with `201 Created`).
    #[must_use]
    pub fn with_location(self, location: HeaderValue) -> Self {
        self.with_header(header::LOCATION, location)
    }

    /// Returns the numeric HTTP `2xx` status code.
    #[must_use]
    pub fn status(&self) -> u16 {
        self.status.as_u16()
    }

    /// Returns the typed [`actix_web::http::StatusCode`].
    #[must_use]
    pub const fn status_code(&self) -> StatusCode {
        self.status
    }

    /// Returns a reference to the wrapped response payload.
    #[must_use]
    pub const fn data(&self) -> &T {
        &self.data
    }

    /// Consumes the envelope and returns the inner payload.
    #[must_use]
    pub fn into_data(self) -> T {
        self.data
    }

    /// Returns the HTTP response headers attached to this response.
    #[must_use]
    pub fn headers(&self) -> &[(HeaderName, HeaderValue)] {
        &self.headers
    }

    /// Builds a borrowed [`ApiResponseBody`] view of this response.
    #[must_use]
    pub fn to_body(&self) -> ApiResponseBody<&T> {
        ApiResponseBody {
            success: true,
            status: self.status.as_u16(),
            data: &self.data,
        }
    }
}

impl ApiResponse<()> {
    /// Represents a `204 No Content` response with an empty HTTP body.
    #[must_use]
    pub const fn no_content() -> Self {
        Self {
            status: StatusCode::NO_CONTENT,
            data: (),
            headers: Vec::new(),
        }
    }
}

impl ApiResponse<serde_json::Value> {
    /// Represents a `204 No Content` response with an empty HTTP body.
    #[must_use]
    pub const fn empty() -> Self {
        Self {
            status: StatusCode::NO_CONTENT,
            data: serde_json::Value::Null,
            headers: Vec::new(),
        }
    }
}

impl<T: Serialize> Responder for ApiResponse<T> {
    type Body = BoxBody;

    fn respond_to(self, _req: &HttpRequest) -> HttpResponse<Self::Body> {
        let mut builder = HttpResponse::build(self.status);
        for (name, value) in self.headers {
            builder.append_header((name, value));
        }

        if self.status == StatusCode::NO_CONTENT {
            return builder.finish();
        }

        builder.json(ApiResponseBody {
            success: true,
            status: self.status.as_u16(),
            data: self.data,
        })
    }
}

#[cfg(test)]
mod tests {
    use actix_web::{App, test as actix_test, web};
    use serde_json::{Value, json};

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn helpers_assign_exact_status_codes_and_clamp_non_success() {
        assert_eq!(ApiResponse::ok("ping").status(), 200);
        assert_eq!(ApiResponse::created(1_u32).status(), 201);
        assert_eq!(ApiResponse::accepted("queued").status(), 202);
        assert_eq!(ApiResponse::no_content().status(), 204);
        assert_eq!(ApiResponse::empty().status(), 204);
        assert_eq!(
            ApiResponse::with_status(StatusCode::PARTIAL_CONTENT, "chunk").status(),
            206
        );
        assert_eq!(
            ApiResponse::with_status(StatusCode::INTERNAL_SERVER_ERROR, "oops").status(),
            200
        );
    }

    #[actix_web::test]
    async fn responder_emits_expected_statuses_headers_and_json_envelopes() -> TestResult {
        let app = actix_test::init_service(
            App::new()
                .route("/ok", web::get().to(|| async { ApiResponse::ok("pong") }))
                .route(
                    "/created",
                    web::post().to(|| async {
                        ApiResponse::created(42_u64)
                            .with_location(HeaderValue::from_static("/items/42"))
                    }),
                )
                .route(
                    "/accepted",
                    web::post().to(|| async { ApiResponse::accepted("queued") }),
                )
                .route(
                    "/partial",
                    web::get().to(|| async {
                        ApiResponse::with_status(StatusCode::PARTIAL_CONTENT, "slice")
                    }),
                )
                .route(
                    "/no-content",
                    web::delete().to(|| async {
                        ApiResponse::no_content().with_header(
                            HeaderName::from_static("x-deleted"),
                            HeaderValue::from_static("true"),
                        )
                    }),
                )
                .route(
                    "/empty",
                    web::delete().to(|| async { ApiResponse::empty() }),
                )
                .route(
                    "/err",
                    web::get().to(|| async {
                        ApiResult::<&'static str>::Err(ApiError::custom(
                            StatusCode::PAYMENT_REQUIRED,
                            "INSUFFICIENT_CREDITS",
                            "Need 5 credits.",
                        ))
                    }),
                ),
        )
        .await;

        let ok_resp =
            actix_test::call_service(&app, actix_test::TestRequest::get().uri("/ok").to_request())
                .await;
        assert_eq!(ok_resp.status(), StatusCode::OK);
        let ok_json: Value = actix_test::read_body_json(ok_resp).await;
        assert_eq!(
            ok_json,
            json!({ "success": true, "status": 200, "data": "pong" })
        );

        let created_resp = actix_test::call_service(
            &app,
            actix_test::TestRequest::post().uri("/created").to_request(),
        )
        .await;
        assert_eq!(created_resp.status(), StatusCode::CREATED);
        assert_eq!(
            created_resp.headers().get(header::LOCATION),
            Some(&HeaderValue::from_static("/items/42"))
        );
        let created_json: Value = actix_test::read_body_json(created_resp).await;
        assert_eq!(
            created_json,
            json!({ "success": true, "status": 201, "data": 42 })
        );

        let accepted_resp = actix_test::call_service(
            &app,
            actix_test::TestRequest::post()
                .uri("/accepted")
                .to_request(),
        )
        .await;
        assert_eq!(accepted_resp.status(), StatusCode::ACCEPTED);
        let accepted_json: Value = actix_test::read_body_json(accepted_resp).await;
        assert_eq!(
            accepted_json,
            json!({ "success": true, "status": 202, "data": "queued" })
        );

        let partial_resp = actix_test::call_service(
            &app,
            actix_test::TestRequest::get().uri("/partial").to_request(),
        )
        .await;
        assert_eq!(partial_resp.status(), StatusCode::PARTIAL_CONTENT);
        let partial_json: Value = actix_test::read_body_json(partial_resp).await;
        assert_eq!(
            partial_json,
            json!({ "success": true, "status": 206, "data": "slice" })
        );

        let no_content_resp = actix_test::call_service(
            &app,
            actix_test::TestRequest::delete()
                .uri("/no-content")
                .to_request(),
        )
        .await;
        assert_eq!(no_content_resp.status(), StatusCode::NO_CONTENT);
        assert_eq!(
            no_content_resp.headers().get("x-deleted"),
            Some(&HeaderValue::from_static("true"))
        );
        assert!(actix_test::read_body(no_content_resp).await.is_empty());

        let empty_resp = actix_test::call_service(
            &app,
            actix_test::TestRequest::delete().uri("/empty").to_request(),
        )
        .await;
        assert_eq!(empty_resp.status(), StatusCode::NO_CONTENT);
        assert!(actix_test::read_body(empty_resp).await.is_empty());

        let err_resp = actix_test::call_service(
            &app,
            actix_test::TestRequest::get().uri("/err").to_request(),
        )
        .await;
        assert_eq!(err_resp.status(), StatusCode::PAYMENT_REQUIRED);
        let err_json: Value = actix_test::read_body_json(err_resp).await;
        assert_eq!(
            err_json,
            json!({
                "success": false,
                "status": 402,
                "code": "INSUFFICIENT_CREDITS",
                "message": "Need 5 credits."
            })
        );

        Ok(())
    }
}
