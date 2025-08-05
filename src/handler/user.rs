use crate::{
    domain::{
        request::{FindAllUsers, RegisterRequest, UpdateUserRequest},
        response::{ApiResponse, ApiResponsePagination, UserResponse, UserResponseDeleteAt},
    },
    errors::AppError,
    middleware::{jwt, validate::SimpleValidatedJson},
    state::AppState,
};
use axum::{
    Json,
    extract::{Extension, Path, Query, State},
    http::StatusCode,
    middleware,
    response::IntoResponse,
    routing::{delete, get, post, put},
};
use serde_json::json;
use std::sync::Arc;
use utoipa_axum::router::OpenApiRouter;

#[utoipa::path(
    get,
    path = "/api/users",
    tag = "User",
    security(
        ("bearer_auth" = [])
    ),
    params(FindAllUsers),
    responses(
        (status = 200, description = "List of user records", body = ApiResponsePagination<Vec<UserResponse>>),
        (status = 401, description = "Unauthorized access", body = String),
        (status = 500, description = "Internal server error", body = String),
    )
)]
pub async fn get_users(
    State(data): State<Arc<AppState>>,
    Query(params): Query<FindAllUsers>,
) -> Result<impl IntoResponse, AppError> {
    let response = data
        .di_container
        .user_service
        .query
        .find_all(&params)
        .await?;
    Ok(Json(response))
}

#[utoipa::path(
    get,
    path = "/api/users/active",
    tag = "User",
    security(("bearer_auth" = [])),
    params(FindAllUsers),
    responses(
        (status = 200, description = "List of active user records", body = ApiResponsePagination<Vec<UserResponse>>),
        (status = 401, description = "Unauthorized access", body = String),
        (status = 500, description = "Internal server error", body = String),
    )
)]
pub async fn get_active_users(
    State(data): State<Arc<AppState>>,
    Query(params): Query<FindAllUsers>,
) -> Result<impl IntoResponse, AppError> {
    let response = data
        .di_container
        .user_service
        .query
        .find_active(&params)
        .await?;
    Ok(Json(response))
}

#[utoipa::path(
    get,
    path = "/api/users/trashed",
    tag = "User",
    security(("bearer_auth" = [])),
    params(FindAllUsers),
    responses(
        (status = 200, description = "List of soft-deleted user records", body = ApiResponsePagination<Vec<UserResponseDeleteAt>>),
        (status = 401, description = "Unauthorized access", body = String),
        (status = 500, description = "Internal server error", body = String),
    )
)]
pub async fn get_trashed_users(
    State(data): State<Arc<AppState>>,
    Query(params): Query<FindAllUsers>,
) -> Result<impl IntoResponse, AppError> {
    let response = data
        .di_container
        .user_service
        .query
        .find_trashed(&params)
        .await?;
    Ok(Json(response))
}

#[utoipa::path(
    get,
    path = "/api/users/{id}",
    tag = "User",
    security(
        ("bearer_auth" = [])
    ),
    params(
        ("id" = i32, Path, description = "User ID")
    ),
    responses(
        (status = 200, description = "User details retrieved successfully", body = ApiResponse<Option<UserResponse>>),
        (status = 401, description = "Unauthorized access", body = String),
        (status = 404, description = "User not found", body = String),
    )
)]
pub async fn get_user(
    State(data): State<Arc<AppState>>,
    Path(id): Path<i32>,
    Extension(_user_id): Extension<i64>,
) -> Result<impl IntoResponse, AppError> {
    let response = data.di_container.user_service.query.find_by_id(id).await?;
    Ok(Json(response))
}

#[utoipa::path(
    post,
    path = "/api/users",
    tag = "User",
    security(
        ("bearer_auth" = [])
    ),
    request_body = RegisterRequest,
    responses(
        (status = 201, description = "User account created successfully", body = ApiResponse<UserResponse>),
        (status = 401, description = "Unauthorized access", body = String),
        (status = 500, description = "Internal server error", body = String),
    )
)]
pub async fn create_user(
    State(data): State<Arc<AppState>>,
    SimpleValidatedJson(body): SimpleValidatedJson<RegisterRequest>,
) -> Result<impl IntoResponse, AppError> {
    let response = data
        .di_container
        .user_service
        .command
        .create_user(&body)
        .await?;
    Ok((StatusCode::CREATED, Json(response)))
}

#[utoipa::path(
    put,
    path = "/api/users/{id}",
    tag = "User",
    security(
        ("bearer_auth" = [])
    ),
    params(
        ("id" = i32, Path, description = "User ID")
    ),
    request_body = UpdateUserRequest,
    responses(
        (status = 200, description = "User record updated successfully", body = ApiResponse<UserResponse>),
        (status = 401, description = "Unauthorized access", body = String),
        (status = 500, description = "Internal server error", body = String),
    )
)]
pub async fn update_user(
    State(data): State<Arc<AppState>>,
    Path(id): Path<i32>,
    SimpleValidatedJson(mut body): SimpleValidatedJson<UpdateUserRequest>,
) -> Result<impl IntoResponse, AppError> {
    body.user_id = Some(id);

    let response = data
        .di_container
        .user_service
        .command
        .update_user(&body)
        .await?;
    Ok(Json(response))
}

#[utoipa::path(
    delete,
    path = "/api/users/trash/{id}",
    tag = "User",
    security(("bearer_auth" = [])),
    params(
        ("id" = i32, Path, description = "User ID")
    ),
    responses(
        (status = 200, description = "User soft-deleted", body = ApiResponse<UserResponseDeleteAt>),
        (status = 401, description = "Unauthorized access"),
        (status = 500, description = "Internal server error"),
    )
)]
pub async fn trash_user_handler(
    State(data): State<Arc<AppState>>,
    Path(id): Path<i32>,
) -> Result<impl IntoResponse, AppError> {
    let response = data
        .di_container
        .user_service
        .command
        .trash_user(id)
        .await?;

    Ok(Json(response))
}

#[utoipa::path(
    put,
    path = "/api/users/restore/{id}",
    tag = "User",
    security(("bearer_auth" = [])),
    params(
        ("id" = i32, Path, description = "User ID")
    ),
    responses(
        (status = 200, description = "User restored", body = ApiResponse<UserResponse>),
        (status = 401, description = "Unauthorized access"),
        (status = 500, description = "Internal server error"),
    )
)]
pub async fn restore_user_handler(
    State(data): State<Arc<AppState>>,
    Path(id): Path<i32>,
) -> Result<impl IntoResponse, AppError> {
    let response = data
        .di_container
        .user_service
        .command
        .restore_user(id)
        .await?;

    Ok(Json(response))
}

#[utoipa::path(
    delete,
    path = "/api/users/delete/{id}",
    tag = "User",
    security(
        ("bearer_auth" = [])
    ),
    params(
        ("id" = i32, Path, description = "User ID")
    ),
    responses(
        (status = 200, description = "User record deleted successfully", body = serde_json::Value),
        (status = 401, description = "Unauthorized access", body = String),
        (status = 500, description = "Internal server error", body = String),
    )
)]
pub async fn delete_user(
    State(data): State<Arc<AppState>>,
    Path(id): Path<i32>,
    Extension(_user_id): Extension<i64>,
) -> Result<impl IntoResponse, AppError> {
    data.di_container
        .user_service
        .command
        .delete_user(id)
        .await?;

    Ok(Json(json!({
        "status": "success",
        "message": "User deleted successfully"
    })))
}

#[utoipa::path(
    put,
    path = "/api/users/restore-all",
    tag = "User",
    security(
        ("bearer_auth" = [])
    ),
    responses(
        (status = 200, description = "All soft-deleted users restored", body = serde_json::Value),
        (status = 500, description = "Internal server error", body = String),
    )
)]
pub async fn restore_all_user_handler(
    State(data): State<Arc<AppState>>,
) -> Result<impl IntoResponse, AppError> {
    let _response = data
        .di_container
        .user_service
        .command
        .restore_all_user()
        .await?;

    Ok(Json(json!({
        "status": "success",
        "message": "success restore all"
    })))
}

#[utoipa::path(
    delete,
    path = "/api/users/delete-all",
    tag = "User",
    security(
        ("bearer_auth" = [])
    ),
    responses(
        (status = 200, description = "All soft-deleted users permanently deleted", body = serde_json::Value),
        (status = 500, description = "Internal server error", body = String),
    )
)]
pub async fn delete_all_user_handler(
    State(data): State<Arc<AppState>>,
) -> Result<impl IntoResponse, AppError> {
    let _response = data
        .di_container
        .user_service
        .command
        .delete_all_user()
        .await?;

    Ok(Json(json!({
        "status": "success",
        "message": "success delete all"
    })))
}

pub fn users_routes(app_state: Arc<AppState>) -> OpenApiRouter {
    OpenApiRouter::new()
        .route("/api/users", get(get_users))
        .route("/api/users/active", get(get_active_users))
        .route("/api/users/trashed", get(get_trashed_users))
        .route("/api/users/{id}", get(get_user))
        .route("/api/users", post(create_user))
        .route("/api/users/{id}", put(update_user))
        .route("/api/users/trash/{id}", delete(trash_user_handler))
        .route("/api/users/restore/{id}", put(restore_user_handler))
        .route("/api/users/restore-all", put(restore_all_user_handler))
        .route("/api/users/delete/{id}", delete(delete_user))
        .route("/api/users/delete-all", delete(delete_all_user_handler))
        .route_layer(middleware::from_fn_with_state(app_state.clone(), jwt::auth))
        .with_state(app_state)
}
