# api-res-error-msg

`api-res-error-msg` provides typed JSON API response and error envelopes for Actix-web services. Every handler and extractor returns a predictable wire schema through `ApiResponse<T>` and `ApiError`.

## Core Components

- `ApiResponse<T>`: wraps `2xx` payloads in `{ "success": true, "status": <u16>, "data": <T> }`, emits an empty body for `204 No Content`, and supports custom response headers (`with_location`, `with_header`).
- `ApiError`: implements `actix_web::ResponseError` and returns `{ "success": false, "status": <u16>, "code": "<CODE>", "message": "..." }` with optional `details` and response headers (`with_retry_after`, `with_www_authenticate`, `with_allow`, `with_header`).
- Server-side `500` diagnostics with wire redaction: `ApiError::internal_with_message`, `ApiError::from_source`, and `ApiError::with_source` preserve the real failure for `Display`, `std::error::Error::source`, and optional `tracing` logs while sending only `INTERNAL_ERROR_MESSAGE` (and no `details`) to clients.
- `ErrorCode`: covers 16 standard HTTP `4xx` and `5xx` error codes plus `ErrorCode::custom` for domain-specific error codes.
- `extractors`: drop-in `json_config`, `query_config`, and `path_config` adapters so Actix-web extractor errors serialize as `ApiError` JSON instead of plain-text `400` bodies.
- `ApiResult<T>`: aliases `Result<ApiResponse<T>, ApiError>` for concise Actix-web handler signatures.

## Prerequisites

- Rust `1.85` or newer (Edition `2024`).
- `actix-web` `4.x`.

## Quickstart

1. Add the crate to your Rust project:

```bash
cargo add api-res-error-msg
# Optional: auto-log 5xx server errors via tracing
cargo add api-res-error-msg --features tracing
```

2. Wire extractor error handlers and return `ApiResult<T>` from Actix-web handlers:

```rust
use actix_web::{App, HttpServer, get, http::header::HeaderValue, http::StatusCode, post, web};
use api_res_error_msg::{ApiError, ApiResponse, ApiResult, extractors};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
struct CreateItem {
    name: String,
}

#[derive(Serialize)]
struct Item {
    id: u64,
    name: String,
}

#[post("/items")]
async fn create_item(body: web::Json<CreateItem>) -> ApiResult<Item> {
    let item = Item { id: 1, name: body.into_inner().name };
    Ok(ApiResponse::created(item).with_location(HeaderValue::from_static("/items/1")))
}

#[get("/credits")]
async fn check_credits() -> ApiResult<&'static str> {
    Err(ApiError::custom(
        StatusCode::PAYMENT_REQUIRED,
        "INSUFFICIENT_CREDITS",
        "Add credits before you retry.",
    ))
}

fn configure_app() -> App<
    impl actix_web::dev::ServiceFactory<
        actix_web::dev::ServiceRequest,
        Config = (),
        Response = actix_web::dev::ServiceResponse,
        Error = actix_web::Error,
        InitError = (),
    >,
> {
    App::new()
        .app_data(extractors::json_config(web::JsonConfig::default().limit(65_536)))
        .app_data(extractors::query_config(web::QueryConfig::default()))
        .app_data(extractors::path_config(web::PathConfig::default()))
        .service(create_item)
        .service(check_credits)
}
```

## Wire Format

Success responses (`200`, `201`, `202`, or custom `2xx` status):

```json
{
  "success": true,
  "status": 200,
  "data": { "id": 42 }
}
```

Empty responses (`ApiResponse::no_content()` or `ApiResponse::empty()`): HTTP `204 No Content` with zero body bytes (attached headers are preserved).

Error responses:

```json
{
  "success": false,
  "status": 409,
  "code": "EMAIL_CONFLICT",
  "message": "An account with this email already exists.",
  "details": { "field": "email" }
}
```

The `details` key is omitted when `None` and always stripped on HTTP `500` responses.

## Safety and Security Guarantees

- `#![forbid(unsafe_code)]` prevents unsafe memory operations across the crate.
- Zero `unwrap()`, `expect()`, or `panic!()` calls exist in library code.
- Encapsulated fields on `ApiResponse` and `ApiError` prevent desynchronized status codes or flipped `success` flags.
- Any `ErrorCode::Custom` status outside `400..=599` clamps to `500 Internal Server Error` and triggers client-side redaction.

## License

Dual-licensed under `MIT` or `Apache-2.0`, at your option.
