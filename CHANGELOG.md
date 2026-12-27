# Changelog

All notable changes to `api-res-error-msg` are documented in this file.

## [0.1.0] - 2026-12-27

### Added

- Encapsulated `ApiResponse<T>` and `ApiResponseBody<T>` implementing `actix_web::Responder` with `ok`, `created`, `accepted`, `with_status`, `no_content`, `empty`, `with_header`, and `with_location`.
- Boxed (`8`-byte) `ApiError` and `ApiErrorBody` implementing `actix_web::ResponseError` with structured JSON envelopes, optional `details`, and HTTP header helpers (`with_header`, `with_retry_after`, `with_www_authenticate`, `with_allow`).
- Server-side `500` diagnostic preservation via `internal_with_message`, `from_source`, `with_source`, `diagnostic_message`, `Display`, and `std::error::Error::source`, while redacting client wire payloads to `INTERNAL_ERROR_MESSAGE`.
- `ErrorCode` with 16 standard HTTP `4xx`/`5xx` variants plus `ErrorCode::custom` and status/code clamping invariants.
- `extractors` module (`json_config`, `query_config`, `path_config`) and `From` conversions for Actix-web `JsonPayloadError`, `QueryPayloadError`, and `PathError`.
- Optional `tracing` feature that automatically logs `5xx` server errors with diagnostic context and source chains.
- Runnable `examples/basic_api.rs` example and `ApiResult<T>` handler return alias.
