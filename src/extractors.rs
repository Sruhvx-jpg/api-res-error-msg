//! Actix-web extractor error adapters returning [`ApiError`] JSON envelopes.
//!
//! By default, Actix-web returns plain-text `400 Bad Request` bodies when
//! [`actix_web::web::Json`], [`actix_web::web::Query`], or [`actix_web::web::Path`]
//! extractors fail. Register these helpers via `App::app_data` so extractor
//! failures follow the same JSON error envelope as your handlers.

use actix_web::error::{JsonPayloadError, PathError, QueryPayloadError};
use actix_web::web::{JsonConfig, PathConfig, QueryConfig};

use crate::error::ApiError;

impl From<JsonPayloadError> for ApiError {
    fn from(err: JsonPayloadError) -> Self {
        match err {
            JsonPayloadError::OverflowKnownLength { length, limit } => Self::payload_too_large(
                format!("JSON payload size ({length} bytes) exceeds limit ({limit} bytes)."),
            ),
            JsonPayloadError::Overflow { limit } => {
                Self::payload_too_large(format!("JSON payload exceeds limit ({limit} bytes)."))
            }
            JsonPayloadError::ContentType => {
                Self::unsupported_media_type("Content-Type must be application/json.")
            }
            JsonPayloadError::Deserialize(de_err) => {
                let message = format!("Invalid JSON payload: {de_err}");
                Self::bad_request(message).with_source(de_err)
            }
            other => Self::bad_request(format!("Invalid JSON payload: {other}")),
        }
    }
}

impl From<QueryPayloadError> for ApiError {
    fn from(err: QueryPayloadError) -> Self {
        match err {
            QueryPayloadError::Deserialize(de_err) => {
                let message = format!("Invalid query parameters: {de_err}");
                Self::bad_request(message).with_source(de_err)
            }
            other => Self::bad_request(format!("Invalid query parameters: {other}")),
        }
    }
}

impl From<PathError> for ApiError {
    fn from(err: PathError) -> Self {
        match err {
            PathError::Deserialize(de_err) => {
                let message = format!("Invalid path parameters: {de_err}");
                Self::bad_request(message).with_source(de_err)
            }
            other => Self::bad_request(format!("Invalid path parameters: {other}")),
        }
    }
}

/// Attaches an [`ApiError`] error handler to a [`JsonConfig`].
#[must_use]
pub fn json_config(config: JsonConfig) -> JsonConfig {
    config.error_handler(|err, _req| ApiError::from(err).into())
}

/// Attaches an [`ApiError`] error handler to a [`QueryConfig`].
#[must_use]
pub fn query_config(config: QueryConfig) -> QueryConfig {
    config.error_handler(|err, _req| ApiError::from(err).into())
}

/// Attaches an [`ApiError`] error handler to a [`PathConfig`].
#[must_use]
pub fn path_config(config: PathConfig) -> PathConfig {
    config.error_handler(|err, _req| ApiError::from(err).into())
}

#[cfg(test)]
mod tests {
    use actix_web::http::StatusCode;
    use actix_web::{App, test as actix_test, web};
    use serde::Deserialize;
    use serde_json::{Value, json};

    use super::*;
    use crate::{ApiResponse, ApiResult};

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[derive(Deserialize)]
    struct CreateItem {
        name: String,
    }

    #[derive(Deserialize)]
    struct PageQuery {
        page: u32,
    }

    async fn create_item(body: web::Json<CreateItem>) -> ApiResult<String> {
        Ok(ApiResponse::created(body.into_inner().name))
    }

    async fn list_items(query: web::Query<PageQuery>) -> ApiResult<u32> {
        Ok(ApiResponse::ok(query.into_inner().page))
    }

    async fn get_item(id: web::Path<u64>) -> ApiResult<u64> {
        Ok(ApiResponse::ok(id.into_inner()))
    }

    #[actix_web::test]
    async fn extractor_errors_emit_standard_api_error_envelopes() -> TestResult {
        let app = actix_test::init_service(
            App::new()
                .app_data(json_config(JsonConfig::default().limit(32)))
                .app_data(query_config(QueryConfig::default()))
                .app_data(path_config(PathConfig::default()))
                .route("/items", web::post().to(create_item))
                .route("/items", web::get().to(list_items))
                .route("/items/{id}", web::get().to(get_item)),
        )
        .await;

        // Wrong Content-Type -> 415 UNSUPPORTED_MEDIA_TYPE
        let ct_resp = actix_test::call_service(
            &app,
            actix_test::TestRequest::post()
                .uri("/items")
                .insert_header(("content-type", "text/plain"))
                .set_payload("{\"name\":\"a\"}")
                .to_request(),
        )
        .await;
        assert_eq!(ct_resp.status(), StatusCode::UNSUPPORTED_MEDIA_TYPE);
        let ct_json: Value = actix_test::read_body_json(ct_resp).await;
        assert_eq!(ct_json.get("success"), Some(&Value::Bool(false)));
        assert_eq!(ct_json.get("status"), Some(&json!(415)));
        assert_eq!(ct_json.get("code"), Some(&json!("UNSUPPORTED_MEDIA_TYPE")));

        // Oversized JSON -> 413 PAYLOAD_TOO_LARGE
        let big_resp = actix_test::call_service(
            &app,
            actix_test::TestRequest::post()
                .uri("/items")
                .insert_header(("content-type", "application/json"))
                .set_payload("{\"name\":\"this string is way longer than 32 bytes\"}")
                .to_request(),
        )
        .await;
        assert_eq!(big_resp.status(), StatusCode::PAYLOAD_TOO_LARGE);
        let big_json: Value = actix_test::read_body_json(big_resp).await;
        assert_eq!(big_json.get("code"), Some(&json!("PAYLOAD_TOO_LARGE")));

        // Malformed JSON -> 400 BAD_REQUEST
        let bad_json_resp = actix_test::call_service(
            &app,
            actix_test::TestRequest::post()
                .uri("/items")
                .insert_header(("content-type", "application/json"))
                .set_payload("{}")
                .to_request(),
        )
        .await;
        assert_eq!(bad_json_resp.status(), StatusCode::BAD_REQUEST);
        let bad_json: Value = actix_test::read_body_json(bad_json_resp).await;
        assert_eq!(bad_json.get("code"), Some(&json!("BAD_REQUEST")));

        // Invalid query -> 400 BAD_REQUEST
        let bad_query_resp = actix_test::call_service(
            &app,
            actix_test::TestRequest::get()
                .uri("/items?page=abc")
                .to_request(),
        )
        .await;
        assert_eq!(bad_query_resp.status(), StatusCode::BAD_REQUEST);
        let bad_query: Value = actix_test::read_body_json(bad_query_resp).await;
        assert_eq!(bad_query.get("code"), Some(&json!("BAD_REQUEST")));

        // Invalid path -> 400 BAD_REQUEST
        let bad_path_resp = actix_test::call_service(
            &app,
            actix_test::TestRequest::get()
                .uri("/items/not-a-number")
                .to_request(),
        )
        .await;
        assert_eq!(bad_path_resp.status(), StatusCode::BAD_REQUEST);
        let bad_path: Value = actix_test::read_body_json(bad_path_resp).await;
        assert_eq!(bad_path.get("code"), Some(&json!("BAD_REQUEST")));

        Ok(())
    }
}
