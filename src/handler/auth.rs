use crate::{
    domain::{
        request::{CreateResetPasswordRequest, LoginRequest, RegisterRequest, VerifyCodeQuery},
        response::{ApiResponse, TokenResponse, UserResponse},
    },
    errors::AppError,
    middleware::{jwt, validate::SimpleValidatedJson},
    state::AppState,
};
use axum::{
    extract::{Query, State}, middleware, response::IntoResponse, routing::{get, post}, Extension, Json
};
use std::sync::Arc;
use utoipa_axum::router::OpenApiRouter;

pub async fn health_checker_handler() -> impl IntoResponse {
    const MESSAGE: &str = "JWT Authentication in Rust using Axum, Postgres, and SQLX";

    let json_response = serde_json::json!({
        "status": "success",
        "message": MESSAGE
    });

    Json(json_response)
}

#[utoipa::path(
    post,
    path = "/api/auth/login",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "Login successful", body = ApiResponse<TokenResponse>),
        (status = 401, description = "Invalid credentials")
    ),
    tag = "Auth"
)]
pub async fn login_user_handler(
    State(data): State<Arc<AppState>>,
    SimpleValidatedJson(body): SimpleValidatedJson<LoginRequest>,
) -> Result<impl IntoResponse, AppError> {
    let response = data.di_container.auth_service.login.login(&body).await?;
    Ok(Json(response))
}

#[utoipa::path(
    post,
    path = "/api/auth/register",
    request_body = RegisterRequest,
    responses(
        (status = 200, description = "Login successful", body = ApiResponse<UserResponse>),
        (status = 401, description = "Unauthorized")
    ),
    tag = "Auth"
)]
pub async fn register_user_handler(
    State(data): State<Arc<AppState>>,
    SimpleValidatedJson(body): SimpleValidatedJson<RegisterRequest>,
) -> Result<impl IntoResponse, AppError> {
    let response = data
        .di_container
        .auth_service
        .register
        .register(&body)
        .await?;
    Ok(Json(response))
}

#[utoipa::path(
    post,
    path = "/api/auth/forgot-password",
    request_body(content = String, description = "Email to reset password", content_type = "application/json"),
    responses(
        (status = 200, description = "Reset link sent", body = ApiResponse<bool>),
        (status = 500, description = "Internal Server Error")
    ),
    tag = "Auth"
)]
pub async fn forgot_password_handler(
    State(data): State<Arc<AppState>>,
    Json(email): Json<String>,
) -> Result<impl IntoResponse, AppError> {
    let response = data
        .di_container
        .auth_service
        .passreset
        .forgot(&email)
        .await?;
    Ok(Json(response))
}

#[utoipa::path(
    post,
    path = "/api/auth/reset-password",
    request_body = CreateResetPasswordRequest,
    responses(
        (status = 200, description = "Password reset successful", body = ApiResponse<bool>),
        (status = 400, description = "Invalid code or request")
    ),
    tag = "Auth"
)]
pub async fn reset_password_handler(
    State(data): State<Arc<AppState>>,
    SimpleValidatedJson(body): SimpleValidatedJson<CreateResetPasswordRequest>,
) -> Result<impl IntoResponse, AppError> {
    let response = data
        .di_container
        .auth_service
        .passreset
        .reset_password(&body)
        .await?;
    Ok(Json(response))
}

#[utoipa::path(
    get, 
    path = "/api/auth/verify-code",
    params(
        ("verify_code" = String, Query, description = "Verification code to verify")
    ),
    responses(
        (status = 200, description = "Code verified", body = ApiResponse<bool>),
        (status = 400, description = "Invalid code")
    ),
    tag = "Auth"
)]
pub async fn verify_code_handler(
    State(data): State<Arc<AppState>>,
    Query(query): Query<VerifyCodeQuery>,
) -> Result<impl IntoResponse, AppError> {
    let response = data
        .di_container
        .auth_service
        .passreset
        .verify_code(&query.verify_code)
        .await?;
    Ok(Json(response))
}

#[utoipa::path(
    post,
    path = "/api/auth/refresh",
    request_body(content = String, description = "Refresh token", content_type = "application/json"),
    responses(
        (status = 200, description = "Token refreshed", body = ApiResponse<TokenResponse>),
        (status = 401, description = "Invalid or expired refresh token")
    ),
    tag = "Auth"
)]
pub async fn refresh_token_handler(
    State(data): State<Arc<AppState>>,
    Json(token): Json<String>,
) -> Result<impl IntoResponse, AppError> {
    let response = data
        .di_container
        .auth_service
        .identity
        .refresh_token(&token)
        .await?;
    Ok(Json(response))
}

#[utoipa::path(
    get,
    path = "/api/auth/me",
    responses(
        (status = 200, description = "Get Me user", body = ApiResponse<UserResponse>)
    ),
    security(
        ("bearer_auth" = [])
    ),
    tag = "Auth",
)]
pub async fn get_me_handler(
    State(data): State<Arc<AppState>>,
    Extension(user_id): Extension<i32>,
) -> Result<impl IntoResponse, AppError> {
    let response = data
        .di_container
        .auth_service
        .identity
        .get_me(user_id)
        .await?;
    Ok(Json(response))
}

pub fn auth_routes(app_state: Arc<AppState>) -> OpenApiRouter {
    let public_routes = OpenApiRouter::new()
        .route("/api/auth/register", post(register_user_handler))
        .route("/api/auth/login", post(login_user_handler))
        .route("/api/auth/verify-code", get(verify_code_handler))
        .route("/api/healthchecker", get(health_checker_handler));

    let private_routes = OpenApiRouter::new()
        .route("/api/auth/me", get(get_me_handler))
        .route("/api/auth/forgot-password", post(forgot_password_handler))
        .route("/api/auth/reset-password", post(reset_password_handler))
        .route("/api/auth/refresh", post(refresh_token_handler))
        .route_layer(middleware::from_fn_with_state(app_state.clone(), jwt::auth));

    public_routes.merge(private_routes).with_state(app_state)
}
