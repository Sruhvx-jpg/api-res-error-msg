use std::borrow::Cow;
use std::error::Error as StdError;
use std::fmt;

use actix_web::body::BoxBody;
use actix_web::http::header::{self, HeaderName, HeaderValue};
use actix_web::http::{Method, StatusCode};
use actix_web::{HttpResponse, ResponseError};
use serde::{Deserialize, Serialize, Serializer};

/// Safe generic message returned to clients for all `500` internal errors.
pub const INTERNAL_ERROR_MESSAGE: &str = "An internal server error occurred.";

/// Machine-readable API error code taxonomy with extensible custom codes.
///
/// Standard variants map directly to canonical HTTP `4xx` and `5xx` status
/// codes. Use [`ErrorCode::custom`] to declare domain-specific error codes
/// such as `EMAIL_CONFLICT` or `INSUFFICIENT_CREDITS` without forking the crate.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ErrorCode {
    /// `400 Bad Request` (`BAD_REQUEST`).
    BadRequest,
    /// `401 Unauthorized` (`UNAUTHORIZED`).
    Unauthorized,
    /// `402 Payment Required` (`PAYMENT_REQUIRED`).
    PaymentRequired,
    /// `403 Forbidden` (`FORBIDDEN`).
    Forbidden,
    /// `404 Not Found` (`NOT_FOUND`).
    NotFound,
    /// `405 Method Not Allowed` (`METHOD_NOT_ALLOWED`).
    MethodNotAllowed,
    /// `409 Conflict` (`CONFLICT`).
    Conflict,
    /// `410 Gone` (`GONE`).
    Gone,
    /// `413 Payload Too Large` (`PAYLOAD_TOO_LARGE`).
    PayloadTooLarge,
    /// `415 Unsupported Media Type` (`UNSUPPORTED_MEDIA_TYPE`).
    UnsupportedMediaType,
    /// `422 Unprocessable Entity` (`UNPROCESSABLE_ENTITY`).
    UnprocessableEntity,
    /// `429 Too Many Requests` (`TOO_MANY_REQUESTS`).
    TooManyRequests,
    /// `500 Internal Server Error` (`INTERNAL_ERROR`).
    InternalError,
    /// `502 Bad Gateway` (`BAD_GATEWAY`).
    BadGateway,
    /// `503 Service Unavailable` (`SERVICE_UNAVAILABLE`).
    ServiceUnavailable,
    /// `504 Gateway Timeout` (`GATEWAY_TIMEOUT`).
    GatewayTimeout,
    /// Application-defined error code paired with an HTTP `4xx` or `5xx` status.
    Custom {
        /// Numeric HTTP status code (`400..=599`).
        status: u16,
        /// Machine-readable code string (for example, `"EMAIL_CONFLICT"`).
        code: Cow<'static, str>,
    },
}

impl ErrorCode {
    /// Creates a custom machine-readable error code for any HTTP `4xx` or `5xx` status.
    ///
    /// If `status` is outside `400..=599`, this method clamps it to `500 Internal Server Error`
    /// so an error response never emits a success status. If `code` is empty or
    /// whitespace-only, this method falls back to `"INTERNAL_ERROR"`.
    #[must_use]
    pub fn custom(status: StatusCode, code: impl Into<Cow<'static, str>>) -> Self {
        let clamped_status = if status.is_client_error() || status.is_server_error() {
            status.as_u16()
        } else {
            StatusCode::INTERNAL_SERVER_ERROR.as_u16()
        };

        let raw_code = code.into();
        let trimmed = raw_code.trim();
        let normalized = if trimmed.is_empty() {
            Cow::Borrowed("INTERNAL_ERROR")
        } else if trimmed.len() == raw_code.len() {
            raw_code
        } else {
            Cow::Owned(trimmed.to_owned())
        };

        Self::Custom {
            status: clamped_status,
            code: normalized,
        }
    }

    /// Returns the numeric HTTP status code (`400..=599`).
    ///
    /// Any manually constructed [`ErrorCode::Custom`] with a status outside
    /// `400..=599` is clamped to `500`.
    #[must_use]
    pub const fn http_status(&self) -> u16 {
        match self {
            Self::BadRequest => 400,
            Self::Unauthorized => 401,
            Self::PaymentRequired => 402,
            Self::Forbidden => 403,
            Self::NotFound => 404,
            Self::MethodNotAllowed => 405,
            Self::Conflict => 409,
            Self::Gone => 410,
            Self::PayloadTooLarge => 413,
            Self::UnsupportedMediaType => 415,
            Self::UnprocessableEntity => 422,
            Self::TooManyRequests => 429,
            Self::InternalError => 500,
            Self::BadGateway => 502,
            Self::ServiceUnavailable => 503,
            Self::GatewayTimeout => 504,
            Self::Custom { status, .. } => {
                if *status >= 400 && *status <= 599 {
                    *status
                } else {
                    500
                }
            }
        }
    }

    /// Returns the [`actix_web::http::StatusCode`] mapped to this error code.
    #[must_use]
    pub fn status_code(&self) -> StatusCode {
        match self {
            Self::BadRequest => StatusCode::BAD_REQUEST,
            Self::Unauthorized => StatusCode::UNAUTHORIZED,
            Self::PaymentRequired => StatusCode::PAYMENT_REQUIRED,
            Self::Forbidden => StatusCode::FORBIDDEN,
            Self::NotFound => StatusCode::NOT_FOUND,
            Self::MethodNotAllowed => StatusCode::METHOD_NOT_ALLOWED,
            Self::Conflict => StatusCode::CONFLICT,
            Self::Gone => StatusCode::GONE,
            Self::PayloadTooLarge => StatusCode::PAYLOAD_TOO_LARGE,
            Self::UnsupportedMediaType => StatusCode::UNSUPPORTED_MEDIA_TYPE,
            Self::UnprocessableEntity => StatusCode::UNPROCESSABLE_ENTITY,
            Self::TooManyRequests => StatusCode::TOO_MANY_REQUESTS,
            Self::InternalError => StatusCode::INTERNAL_SERVER_ERROR,
            Self::BadGateway => StatusCode::BAD_GATEWAY,
            Self::ServiceUnavailable => StatusCode::SERVICE_UNAVAILABLE,
            Self::GatewayTimeout => StatusCode::GATEWAY_TIMEOUT,
            Self::Custom { .. } => StatusCode::from_u16(self.http_status())
                .unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
        }
    }

    /// Returns the machine-readable string representation of this error code.
    ///
    /// Empty or whitespace-only custom codes fall back to `"INTERNAL_ERROR"`.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::BadRequest => "BAD_REQUEST",
            Self::Unauthorized => "UNAUTHORIZED",
            Self::PaymentRequired => "PAYMENT_REQUIRED",
            Self::Forbidden => "FORBIDDEN",
            Self::NotFound => "NOT_FOUND",
            Self::MethodNotAllowed => "METHOD_NOT_ALLOWED",
            Self::Conflict => "CONFLICT",
            Self::Gone => "GONE",
            Self::PayloadTooLarge => "PAYLOAD_TOO_LARGE",
            Self::UnsupportedMediaType => "UNSUPPORTED_MEDIA_TYPE",
            Self::UnprocessableEntity => "UNPROCESSABLE_ENTITY",
            Self::TooManyRequests => "TOO_MANY_REQUESTS",
            Self::InternalError => "INTERNAL_ERROR",
            Self::BadGateway => "BAD_GATEWAY",
            Self::ServiceUnavailable => "SERVICE_UNAVAILABLE",
            Self::GatewayTimeout => "GATEWAY_TIMEOUT",
            Self::Custom { code, .. } => {
                let trimmed = code.trim();
                if trimmed.is_empty() {
                    "INTERNAL_ERROR"
                } else {
                    trimmed
                }
            }
        }
    }

    /// Returns `true` if this error code maps to `500 Internal Server Error`.
    #[must_use]
    pub const fn is_internal(&self) -> bool {
        matches!(self, Self::InternalError) || self.http_status() == 500
    }

    /// Returns `true` if this error code maps to any HTTP `5xx` server error.
    #[must_use]
    pub const fn is_server_error(&self) -> bool {
        self.http_status() >= 500
    }
}

impl fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for ErrorCode {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

/// Standard JSON error envelope serialized by [`ApiError`].
///
/// Internal errors (`500`) always sanitize `message` to [`INTERNAL_ERROR_MESSAGE`]
/// and omit `details`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApiErrorBody {
    /// Always `false` for error envelopes.
    pub success: bool,
    /// Numeric HTTP status code (`400..=599`).
    pub status: u16,
    /// Machine-readable error code string.
    pub code: String,
    /// Client-safe error message.
    pub message: String,
    /// Optional structured error details (omitted when `None` or on `500` errors).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<serde_json::Value>,
}

#[derive(Debug)]
struct ApiErrorInner {
    code: ErrorCode,
    message: String,
    details: Option<serde_json::Value>,
    source: Option<Box<dyn StdError + Send + Sync + 'static>>,
    headers: Vec<(HeaderName, HeaderValue)>,
}

/// Core Actix-web API error type implementing [`actix_web::ResponseError`].
///
/// The inner state is boxed (`8` bytes on the stack) so returning
/// [`crate::ApiResult<T>`] from handlers never inflates `Ok` return frames or
/// triggers `clippy::result_large_err`. Fields are encapsulated so `status`,
/// `code`, and `500` redaction invariants cannot be desynchronized. For `500`
/// responses, the original diagnostic message and optional error source remain
/// accessible server-side via [`fmt::Display`],
/// [`ApiError::diagnostic_message`], and [`std::error::Error::source`], while
/// [`ApiError::to_body`] and HTTP responses always redact to
/// [`INTERNAL_ERROR_MESSAGE`].
#[derive(Debug)]
pub struct ApiError(Box<ApiErrorInner>);

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} ({}): {}",
            self.0.code,
            self.0.code.http_status(),
            self.0.message
        )
    }
}

impl StdError for ApiError {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        self.0
            .source
            .as_deref()
            .map(|err| err as &(dyn StdError + 'static))
    }
}

impl ApiError {
    /// Builds an [`ApiError`] from any [`ErrorCode`] and message.
    ///
    /// For HTTP `500` errors, `message` is kept internally for server-side logs
    /// ([`fmt::Display`] and [`ApiError::diagnostic_message`]) and redacted to
    /// [`INTERNAL_ERROR_MESSAGE`] when serialized for clients.
    #[must_use]
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self(Box::new(ApiErrorInner {
            code,
            message: message.into(),
            details: None,
            source: None,
            headers: Vec::new(),
        }))
    }

    /// Builds an [`ApiError`] with a custom HTTP `4xx`/`5xx` status and domain error code.
    #[must_use]
    pub fn custom(
        status: StatusCode,
        code: impl Into<Cow<'static, str>>,
        message: impl Into<String>,
    ) -> Self {
        Self::new(ErrorCode::custom(status, code), message)
    }

    /// Builds a `500 Internal Server Error` wrapping an underlying server-side cause.
    ///
    /// The underlying error's `Display` output is preserved for server logs and
    /// `std::error::Error::source`, while clients receive only [`INTERNAL_ERROR_MESSAGE`].
    #[must_use]
    pub fn from_source<E>(source: E) -> Self
    where
        E: StdError + Send + Sync + 'static,
    {
        let diagnostic = source.to_string();
        Self(Box::new(ApiErrorInner {
            code: ErrorCode::InternalError,
            message: diagnostic,
            details: None,
            source: Some(Box::new(source)),
            headers: Vec::new(),
        }))
    }

    /// Attaches an underlying error cause for server-side diagnostics and `Error::source()`.
    ///
    /// The source error is never serialized into the client JSON response.
    #[must_use]
    pub fn with_source<E>(mut self, source: E) -> Self
    where
        E: StdError + Send + Sync + 'static,
    {
        self.0.source = Some(Box::new(source));
        self
    }

    /// Attaches optional structured JSON details to a non-`500` error.
    ///
    /// For HTTP `500` errors, details are ignored so internal diagnostics
    /// never serialize to the client.
    #[must_use]
    pub fn with_details(mut self, details: serde_json::Value) -> Self {
        if !self.0.code.is_internal() {
            self.0.details = Some(details);
        }
        self
    }

    /// Appends an HTTP response header to be sent with this error response.
    #[must_use]
    pub fn with_header(mut self, name: HeaderName, value: HeaderValue) -> Self {
        self.0.headers.push((name, value));
        self
    }

    /// Appends a `Retry-After: <seconds>` header (commonly paired with `429` or `503`).
    #[must_use]
    pub fn with_retry_after(self, seconds: u64) -> Self {
        self.with_header(header::RETRY_AFTER, HeaderValue::from(seconds))
    }

    /// Appends a `WWW-Authenticate` header (commonly paired with `401 Unauthorized`).
    #[must_use]
    pub fn with_www_authenticate(self, challenge: HeaderValue) -> Self {
        self.with_header(header::WWW_AUTHENTICATE, challenge)
    }

    /// Appends an `Allow` header listing permitted HTTP methods (commonly paired with `405`).
    #[must_use]
    pub fn with_allow(self, methods: &[Method]) -> Self {
        if methods.is_empty() {
            return self;
        }
        let joined = methods
            .iter()
            .map(Method::as_str)
            .collect::<Vec<_>>()
            .join(", ");
        if let Ok(value) = HeaderValue::from_str(&joined) {
            return self.with_header(header::ALLOW, value);
        }
        self
    }

    /// Returns the numeric HTTP status code (`400..=599`).
    #[must_use]
    pub const fn status(&self) -> u16 {
        self.0.code.http_status()
    }

    /// Returns the typed [`actix_web::http::StatusCode`].
    #[must_use]
    pub fn http_status_code(&self) -> StatusCode {
        self.0.code.status_code()
    }

    /// Returns the [`ErrorCode`] for this error.
    #[must_use]
    pub const fn code(&self) -> &ErrorCode {
        &self.0.code
    }

    /// Returns the client-safe error message that will be serialized on the wire.
    ///
    /// Always returns [`INTERNAL_ERROR_MESSAGE`] for HTTP `500` errors.
    #[must_use]
    pub fn client_message(&self) -> &str {
        if self.0.code.is_internal() {
            INTERNAL_ERROR_MESSAGE
        } else {
            &self.0.message
        }
    }

    /// Returns the unredacted diagnostic message for server-side logging.
    #[must_use]
    pub fn diagnostic_message(&self) -> &str {
        &self.0.message
    }

    /// Returns optional client-safe structured details (`None` for HTTP `500` errors).
    #[must_use]
    pub fn details(&self) -> Option<&serde_json::Value> {
        if self.0.code.is_internal() {
            None
        } else {
            self.0.details.as_ref()
        }
    }

    /// Returns the HTTP response headers attached to this error.
    #[must_use]
    pub fn headers(&self) -> &[(HeaderName, HeaderValue)] {
        &self.0.headers
    }

    /// Builds a `400 Bad Request` error.
    #[must_use]
    pub fn bad_request(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::BadRequest, message)
    }

    /// Builds a `401 Unauthorized` error.
    #[must_use]
    pub fn unauthorized(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::Unauthorized, message)
    }

    /// Builds a `402 Payment Required` error.
    #[must_use]
    pub fn payment_required(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::PaymentRequired, message)
    }

    /// Builds a `403 Forbidden` error.
    #[must_use]
    pub fn forbidden(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::Forbidden, message)
    }

    /// Builds a `404 Not Found` error.
    #[must_use]
    pub fn not_found(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::NotFound, message)
    }

    /// Builds a `405 Method Not Allowed` error.
    #[must_use]
    pub fn method_not_allowed(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::MethodNotAllowed, message)
    }

    /// Builds a `409 Conflict` error.
    #[must_use]
    pub fn conflict(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::Conflict, message)
    }

    /// Builds a `410 Gone` error.
    #[must_use]
    pub fn gone(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::Gone, message)
    }

    /// Builds a `413 Payload Too Large` error.
    #[must_use]
    pub fn payload_too_large(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::PayloadTooLarge, message)
    }

    /// Builds a `415 Unsupported Media Type` error.
    #[must_use]
    pub fn unsupported_media_type(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::UnsupportedMediaType, message)
    }

    /// Builds a `422 Unprocessable Entity` error.
    #[must_use]
    pub fn unprocessable(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::UnprocessableEntity, message)
    }

    /// Builds a `429 Too Many Requests` error.
    #[must_use]
    pub fn too_many_requests(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::TooManyRequests, message)
    }

    /// Builds a `500 Internal Server Error` with the sanitized generic message.
    #[must_use]
    pub fn internal() -> Self {
        Self::new(ErrorCode::InternalError, INTERNAL_ERROR_MESSAGE)
    }

    /// Builds a `500 Internal Server Error` with a server-only diagnostic message.
    ///
    /// Clients still receive [`INTERNAL_ERROR_MESSAGE`].
    #[must_use]
    pub fn internal_with_message(diagnostic: impl Into<String>) -> Self {
        Self::new(ErrorCode::InternalError, diagnostic)
    }

    /// Builds a `502 Bad Gateway` error.
    #[must_use]
    pub fn bad_gateway(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::BadGateway, message)
    }

    /// Builds a `503 Service Unavailable` error.
    #[must_use]
    pub fn service_unavailable(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::ServiceUnavailable, message)
    }

    /// Builds a `504 Gateway Timeout` error.
    #[must_use]
    pub fn gateway_timeout(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::GatewayTimeout, message)
    }

    /// Converts this error into its client-safe serializable [`ApiErrorBody`].
    #[must_use]
    pub fn to_body(&self) -> ApiErrorBody {
        if self.0.code.is_internal() {
            return ApiErrorBody {
                success: false,
                status: 500,
                code: self.0.code.as_str().to_owned(),
                message: INTERNAL_ERROR_MESSAGE.to_owned(),
                details: None,
            };
        }

        ApiErrorBody {
            success: false,
            status: self.0.code.http_status(),
            code: self.0.code.as_str().to_owned(),
            message: self.0.message.clone(),
            details: self.0.details.clone(),
        }
    }
}

impl ResponseError for ApiError {
    fn status_code(&self) -> StatusCode {
        self.0.code.status_code()
    }

    fn error_response(&self) -> HttpResponse<BoxBody> {
        #[cfg(feature = "tracing")]
        if self.0.code.is_server_error() {
            tracing::error!(
                status = self.status(),
                code = self.0.code.as_str(),
                diagnostic = %self.0.message,
                source = ?self.0.source,
                "API server error"
            );
        }

        let mut builder = HttpResponse::build(self.status_code());
        for (name, value) in &self.0.headers {
            builder.append_header((name.clone(), value.clone()));
        }
        builder.json(self.to_body())
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::io;

    use serde_json::{Value, json};

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn api_error_is_pointer_sized() {
        assert_eq!(
            std::mem::size_of::<ApiError>(),
            std::mem::size_of::<usize>()
        );
    }

    #[test]
    fn standard_error_codes_map_to_expected_statuses() {
        let cases = [
            (ErrorCode::BadRequest, 400, "BAD_REQUEST"),
            (ErrorCode::Unauthorized, 401, "UNAUTHORIZED"),
            (ErrorCode::PaymentRequired, 402, "PAYMENT_REQUIRED"),
            (ErrorCode::Forbidden, 403, "FORBIDDEN"),
            (ErrorCode::NotFound, 404, "NOT_FOUND"),
            (ErrorCode::MethodNotAllowed, 405, "METHOD_NOT_ALLOWED"),
            (ErrorCode::Conflict, 409, "CONFLICT"),
            (ErrorCode::Gone, 410, "GONE"),
            (ErrorCode::PayloadTooLarge, 413, "PAYLOAD_TOO_LARGE"),
            (
                ErrorCode::UnsupportedMediaType,
                415,
                "UNSUPPORTED_MEDIA_TYPE",
            ),
            (ErrorCode::UnprocessableEntity, 422, "UNPROCESSABLE_ENTITY"),
            (ErrorCode::TooManyRequests, 429, "TOO_MANY_REQUESTS"),
            (ErrorCode::InternalError, 500, "INTERNAL_ERROR"),
            (ErrorCode::BadGateway, 502, "BAD_GATEWAY"),
            (ErrorCode::ServiceUnavailable, 503, "SERVICE_UNAVAILABLE"),
            (ErrorCode::GatewayTimeout, 504, "GATEWAY_TIMEOUT"),
        ];

        for (code, expected_status, expected_str) in cases {
            assert_eq!(code.http_status(), expected_status);
            assert_eq!(code.status_code().as_u16(), expected_status);
            assert_eq!(code.as_str(), expected_str);
            assert_eq!(code.to_string(), expected_str);
        }
    }

    #[test]
    fn raw_custom_variant_still_enforces_clamping_and_code_fallback() {
        let invalid = ErrorCode::Custom {
            status: 200,
            code: Cow::Borrowed("   "),
        };
        assert_eq!(invalid.http_status(), 500);
        assert_eq!(invalid.status_code(), StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(invalid.as_str(), "INTERNAL_ERROR");
        assert!(invalid.is_internal());
    }

    #[actix_web::test]
    async fn all_standard_errors_serialize_clean_envelope_without_details_key() -> TestResult {
        let cases: Vec<(ApiError, u16, &str)> = vec![
            (
                ApiError::bad_request("Query parameters are malformed."),
                400,
                "BAD_REQUEST",
            ),
            (
                ApiError::unauthorized("Authentication is required."),
                401,
                "UNAUTHORIZED",
            ),
            (
                ApiError::payment_required("Payment is required to continue."),
                402,
                "PAYMENT_REQUIRED",
            ),
            (
                ApiError::forbidden("You do not have access to this resource."),
                403,
                "FORBIDDEN",
            ),
            (
                ApiError::not_found("Requested record does not exist."),
                404,
                "NOT_FOUND",
            ),
            (
                ApiError::method_not_allowed("HTTP method is not allowed on this route."),
                405,
                "METHOD_NOT_ALLOWED",
            ),
            (
                ApiError::conflict("Resource state conflicts with this request."),
                409,
                "CONFLICT",
            ),
            (
                ApiError::gone("This resource is no longer available."),
                410,
                "GONE",
            ),
            (
                ApiError::payload_too_large("Request body exceeds the size limit."),
                413,
                "PAYLOAD_TOO_LARGE",
            ),
            (
                ApiError::unsupported_media_type("Content-Type must be application/json."),
                415,
                "UNSUPPORTED_MEDIA_TYPE",
            ),
            (
                ApiError::unprocessable("Payload failed schema validation."),
                422,
                "UNPROCESSABLE_ENTITY",
            ),
            (
                ApiError::too_many_requests("Rate limit exceeded; retry shortly."),
                429,
                "TOO_MANY_REQUESTS",
            ),
            (ApiError::internal(), 500, "INTERNAL_ERROR"),
            (
                ApiError::bad_gateway("Upstream gateway returned an invalid response."),
                502,
                "BAD_GATEWAY",
            ),
            (
                ApiError::service_unavailable("Service is temporarily unavailable."),
                503,
                "SERVICE_UNAVAILABLE",
            ),
            (
                ApiError::gateway_timeout("Upstream service timed out."),
                504,
                "GATEWAY_TIMEOUT",
            ),
        ];

        assert_eq!(cases.len(), 16);

        let mut messages = HashSet::new();
        for (err, expected_status, expected_code) in cases {
            let resp = err.error_response();
            assert_eq!(resp.status().as_u16(), expected_status);

            let bytes = actix_web::body::to_bytes(resp.into_body()).await?;
            let json_body: Value = serde_json::from_slice(&bytes)?;
            assert_eq!(json_body.get("success"), Some(&Value::Bool(false)));
            assert_eq!(json_body.get("status"), Some(&json!(expected_status)));
            assert_eq!(json_body.get("code"), Some(&json!(expected_code)));
            assert!(json_body.get("details").is_none());

            let msg = json_body
                .get("message")
                .and_then(Value::as_str)
                .ok_or("missing message field")?;
            assert_ne!(msg, "");
            assert!(messages.insert(msg.to_owned()));
        }

        Ok(())
    }

    #[actix_web::test]
    async fn custom_error_code_and_details_serialize_as_flat_envelope() -> TestResult {
        let err = ApiError::custom(
            StatusCode::CONFLICT,
            "EMAIL_CONFLICT",
            "An account with this email already exists.",
        )
        .with_details(json!({ "field": "email" }));

        let resp = err.error_response();
        assert_eq!(resp.status(), StatusCode::CONFLICT);
        let bytes = actix_web::body::to_bytes(resp.into_body()).await?;
        let body: ApiErrorBody = serde_json::from_slice(&bytes)?;

        assert_eq!(
            body,
            ApiErrorBody {
                success: false,
                status: 409,
                code: "EMAIL_CONFLICT".to_owned(),
                message: "An account with this email already exists.".to_owned(),
                details: Some(json!({ "field": "email" })),
            }
        );

        Ok(())
    }

    #[actix_web::test]
    async fn internal_errors_preserve_server_diagnostics_while_redacting_wire_output() -> TestResult
    {
        let sql_msg = "SELECT * FROM secrets WHERE token = 'top-secret'";
        let standard_leak =
            ApiError::internal_with_message(sql_msg).with_details(json!({ "sql": "SELECT 1" }));

        assert_eq!(standard_leak.diagnostic_message(), sql_msg);
        assert!(standard_leak.to_string().contains(sql_msg));
        assert_eq!(standard_leak.client_message(), INTERNAL_ERROR_MESSAGE);
        assert!(standard_leak.details().is_none());

        let io_err = io::Error::new(io::ErrorKind::ConnectionRefused, "postgres down");
        let from_src = ApiError::from_source(io_err);
        assert_eq!(from_src.diagnostic_message(), "postgres down");
        assert!(from_src.to_string().contains("postgres down"));
        assert!(from_src.source().is_some());
        assert_eq!(from_src.client_message(), INTERNAL_ERROR_MESSAGE);

        let custom_500_leak = ApiError::custom(
            StatusCode::INTERNAL_SERVER_ERROR,
            "DB_POOL_CRASH",
            "postgres://user:password@internal:5432/prod",
        )
        .with_details(json!({ "stack": "backtrace" }));

        let clamped_200 = ApiError::custom(StatusCode::OK, "   ", "Should clamp to 500");

        for err in [standard_leak, from_src, custom_500_leak, clamped_200] {
            let resp = err.error_response();
            assert_eq!(resp.status(), StatusCode::INTERNAL_SERVER_ERROR);
            let bytes = actix_web::body::to_bytes(resp.into_body()).await?;
            let json_body: Value = serde_json::from_slice(&bytes)?;
            assert_eq!(json_body.get("success"), Some(&Value::Bool(false)));
            assert_eq!(json_body.get("status"), Some(&json!(500)));
            assert_eq!(
                json_body.get("message"),
                Some(&json!(INTERNAL_ERROR_MESSAGE))
            );
            assert!(json_body.get("details").is_none());
        }

        Ok(())
    }

    #[test]
    fn error_response_attaches_standard_and_custom_headers() {
        let err = ApiError::too_many_requests("Slow down.")
            .with_retry_after(60)
            .with_www_authenticate(HeaderValue::from_static("Bearer realm=\"api\""))
            .with_allow(&[Method::GET, Method::POST])
            .with_header(
                HeaderName::from_static("x-request-id"),
                HeaderValue::from_static("req-42"),
            );

        let resp = err.error_response();
        assert_eq!(resp.status(), StatusCode::TOO_MANY_REQUESTS);
        assert_eq!(
            resp.headers().get(header::RETRY_AFTER),
            Some(&HeaderValue::from_static("60"))
        );
        assert_eq!(
            resp.headers().get(header::WWW_AUTHENTICATE),
            Some(&HeaderValue::from_static("Bearer realm=\"api\""))
        );
        assert_eq!(
            resp.headers().get(header::ALLOW),
            Some(&HeaderValue::from_static("GET, POST"))
        );
        assert_eq!(
            resp.headers().get("x-request-id"),
            Some(&HeaderValue::from_static("req-42"))
        );
    }
}
