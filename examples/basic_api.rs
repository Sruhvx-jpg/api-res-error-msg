//! Minimal Actix-web API showcasing `ApiResponse`, `ApiError`, headers, and extractors.
//!
//! Run with: `cargo run --example basic_api`

use actix_web::http::StatusCode;
use actix_web::http::header::HeaderValue;
use actix_web::{App, HttpServer, delete, get, post, web};
use api_res_error_msg::{ApiError, ApiResponse, ApiResult, extractors};
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Deserialize)]
struct CreateUser {
    email: String,
}

#[derive(Serialize)]
struct User {
    id: u64,
    email: String,
}

#[derive(Deserialize)]
struct PageQuery {
    page: u32,
}

#[post("/users")]
async fn create_user(body: web::Json<CreateUser>) -> ApiResult<User> {
    let email = body.into_inner().email;
    if !email.contains('@') {
        return Err(ApiError::unprocessable("Invalid email address.")
            .with_details(json!({ "field": "email" })));
    }
    if email == "taken@example.com" {
        return Err(ApiError::custom(
            StatusCode::CONFLICT,
            "EMAIL_CONFLICT",
            "An account with this email already exists.",
        ));
    }

    Ok(ApiResponse::created(User { id: 1, email })
        .with_location(HeaderValue::from_static("/users/1")))
}

#[get("/users")]
async fn list_users(query: web::Query<PageQuery>) -> ApiResult<Vec<u64>> {
    if query.page == 0 {
        return Err(ApiError::bad_request("Query `page` must be >= 1."));
    }
    Ok(ApiResponse::ok(vec![1, 2, 3]))
}

#[get("/users/{id}")]
async fn get_user(id: web::Path<u64>) -> ApiResult<User> {
    let user_id = id.into_inner();
    if user_id == 0 {
        return Err(ApiError::not_found("User does not exist."));
    }
    if user_id == 99 {
        // Server logs keep the real cause via Display / Error::source; client gets a generic 500.
        let io_err = std::io::Error::new(std::io::ErrorKind::ConnectionRefused, "db pool offline");
        return Err(ApiError::from_source(io_err));
    }
    Ok(ApiResponse::ok(User {
        id: user_id,
        email: "demo@example.com".to_owned(),
    }))
}

#[delete("/users/{id}")]
async fn delete_user(_id: web::Path<u64>) -> ApiResult<()> {
    Ok(ApiResponse::no_content())
}

#[get("/rate-limited")]
async fn rate_limited() -> ApiResult<&'static str> {
    Err(ApiError::too_many_requests("Rate limit exceeded; retry shortly.").with_retry_after(30))
}

fn configure_routes(cfg: &mut web::ServiceConfig) {
    cfg.app_data(extractors::json_config(
        web::JsonConfig::default().limit(65_536),
    ))
    .app_data(extractors::query_config(web::QueryConfig::default()))
    .app_data(extractors::path_config(web::PathConfig::default()))
    .service(create_user)
    .service(list_users)
    .service(get_user)
    .service(delete_user)
    .service(rate_limited);
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| App::new().configure(configure_routes))
        .bind(("127.0.0.1", 8080))?
        .run()
        .await
}
