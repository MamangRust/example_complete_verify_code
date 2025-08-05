use crate::{
    domain::{
        request::{CreateRoleRequest, FindAllRole, UpdateRoleRequest},
        response::{ApiResponse, ApiResponsePagination, RoleResponse, RoleResponseDeleteAt},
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
    path = "/api/roles",
    tag = "Role",
    security(("bearer_auth" = [])),
    params(FindAllRole),
    responses(
        (status = 200, description = "List of roles", body = ApiResponsePagination<Vec<RoleResponse>>),
        (status = 401, description = "Unauthorized"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn get_roles(
    State(data): State<Arc<AppState>>,
    Query(params): Query<FindAllRole>,
) -> Result<impl IntoResponse, AppError> {
    let response = data
        .di_container
        .role_service
        .query
        .find_all(&params)
        .await?;
    Ok(Json(response))
}

#[utoipa::path(
    get,
    path = "/api/roles/active",
    tag = "Role",
    security(("bearer_auth" = [])),
    params(FindAllRole),
    responses(
        (status = 200, description = "List of active roles", body = ApiResponsePagination<Vec<RoleResponse>>),
        (status = 401, description = "Unauthorized"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn get_active_roles(
    State(data): State<Arc<AppState>>,
    Query(params): Query<FindAllRole>,
) -> Result<impl IntoResponse, AppError> {
    let response = data
        .di_container
        .role_service
        .query
        .find_active(&params)
        .await?;
    Ok(Json(response))
}

#[utoipa::path(
    get,
    path = "/api/roles/trashed",
    tag = "Role",
    security(("bearer_auth" = [])),
    params(FindAllRole),
    responses(
        (status = 200, description = "List of soft-deleted roles", body = ApiResponsePagination<Vec<RoleResponseDeleteAt>>),
        (status = 401, description = "Unauthorized"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn get_trashed_roles(
    State(data): State<Arc<AppState>>,
    Query(params): Query<FindAllRole>,
) -> Result<impl IntoResponse, AppError> {
    let response = data
        .di_container
        .role_service
        .query
        .find_trashed(&params)
        .await?;
    Ok(Json(response))
}

#[utoipa::path(
    get,
    path = "/api/roles/{id}",
    tag = "Role",
    security(("bearer_auth" = [])),
    params(("id" = i32, Path, description = "Role ID")),
    responses(
        (status = 200, description = "Role details", body = ApiResponse<RoleResponse>),
        (status = 404, description = "Role not found"),
        (status = 401, description = "Unauthorized")
    )
)]
pub async fn get_role(
    State(data): State<Arc<AppState>>,
    Path(id): Path<i32>,
    Extension(_user_id): Extension<i64>,
) -> Result<impl IntoResponse, AppError> {
    let response = data.di_container.role_service.query.find_by_id(id).await?;
    Ok(Json(response))
}

#[utoipa::path(
    post,
    path = "/api/roles",
    tag = "Role",
    security(("bearer_auth" = [])),
    request_body = CreateRoleRequest,
    responses(
        (status = 201, description = "Role created", body = ApiResponse<RoleResponse>),
        (status = 400, description = "Validation error"),
        (status = 401, description = "Unauthorized"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn create_role(
    State(data): State<Arc<AppState>>,
    SimpleValidatedJson(body): SimpleValidatedJson<CreateRoleRequest>,
) -> Result<impl IntoResponse, AppError> {
    let response = data
        .di_container
        .role_service
        .command
        .create_role(&body)
        .await?;
    Ok((StatusCode::CREATED, Json(response)))
}

#[utoipa::path(
    put,
    path = "/api/roles/{id}",
    tag = "Role",
    security(("bearer_auth" = [])),
    params(("id" = i32, Path, description = "Role ID")),
    request_body = UpdateRoleRequest,
    responses(
        (status = 200, description = "Role updated", body = ApiResponse<RoleResponse>),
        (status = 404, description = "Role not found"),
        (status = 401, description = "Unauthorized"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn update_role(
    State(data): State<Arc<AppState>>,
    Path(id): Path<i32>,
    SimpleValidatedJson(mut body): SimpleValidatedJson<UpdateRoleRequest>,
) -> Result<impl IntoResponse, AppError> {
    body.id = id;
    let response = data
        .di_container
        .role_service
        .command
        .update_role(&body)
        .await?;
    Ok(Json(response))
}

#[utoipa::path(
    delete,
    path = "/api/roles/trash/{id}",
    tag = "Role",
    security(("bearer_auth" = [])),
    params(("id" = i32, Path, description = "Role ID")),
    responses(
        (status = 200, description = "Role soft-deleted", body = ApiResponse<RoleResponseDeleteAt>),
        (status = 401, description = "Unauthorized"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn trash_role_handler(
    State(data): State<Arc<AppState>>,
    Path(id): Path<i32>,
) -> Result<impl IntoResponse, AppError> {
    let response = data
        .di_container
        .role_service
        .command
        .trash_role(id)
        .await?;
    Ok(Json(response))
}

#[utoipa::path(
    put,
    path = "/api/roles/restore/{id}",
    tag = "Role",
    security(("bearer_auth" = [])),
    params(("id" = i32, Path, description = "Role ID")),
    responses(
        (status = 200, description = "Role restored", body = ApiResponse<RoleResponse>),
        (status = 401, description = "Unauthorized"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn restore_role_handler(
    State(data): State<Arc<AppState>>,
    Path(id): Path<i32>,
) -> Result<impl IntoResponse, AppError> {
    let response = data
        .di_container
        .role_service
        .command
        .restore_role(id)
        .await?;
    Ok(Json(response))
}

#[utoipa::path(
    delete,
    path = "/api/roles/delete/{id}",
    tag = "Role",
    security(("bearer_auth" = [])),
    params(("id" = i32, Path, description = "Role ID")),
    responses(
        (status = 200, description = "Role permanently deleted", body = serde_json::Value),
        (status = 401, description = "Unauthorized"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn delete_role(
    State(data): State<Arc<AppState>>,
    Path(id): Path<i32>,
    Extension(_user_id): Extension<i64>,
) -> Result<impl IntoResponse, AppError> {
    data.di_container
        .role_service
        .command
        .delete_ole(id)
        .await?;
    Ok(Json(json!({
        "status": "success",
        "message": "Role deleted permanently"
    })))
}

#[utoipa::path(
    put,
    path = "/api/roles/restore-all",
    tag = "Role",
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "All trashed roles restored", body = serde_json::Value),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn restore_all_role_handler(
    State(data): State<Arc<AppState>>,
) -> Result<impl IntoResponse, AppError> {
    data.di_container
        .role_service
        .command
        .restore_all_role()
        .await?;
    Ok(Json(json!({
        "status": "success",
        "message": "All roles restored successfully"
    })))
}

#[utoipa::path(
    delete,
    path = "/api/roles/delete-all",
    tag = "Role",
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "All trashed roles permanently deleted", body = serde_json::Value),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn delete_all_role_handler(
    State(data): State<Arc<AppState>>,
) -> Result<impl IntoResponse, AppError> {
    data.di_container
        .role_service
        .command
        .delete_all_role()
        .await?;
    Ok(Json(json!({
        "status": "success",
        "message": "All trashed roles deleted permanently"
    })))
}

pub fn roles_routes(app_state: Arc<AppState>) -> OpenApiRouter {
    OpenApiRouter::new()
        .route("/api/roles", get(get_roles))
        .route("/api/roles/active", get(get_active_roles))
        .route("/api/roles/trashed", get(get_trashed_roles))
        .route("/api/roles/{id}", get(get_role))
        .route("/api/roles", post(create_role))
        .route("/api/roles/{id}", put(update_role))
        .route("/api/roles/trash/{id}", delete(trash_role_handler))
        .route("/api/roles/restore/{id}", put(restore_role_handler))
        .route("/api/roles/restore-all", put(restore_all_role_handler))
        .route("/api/roles/delete/{id}", delete(delete_role))
        .route("/api/roles/delete-all", delete(delete_all_role_handler))
        .route_layer(middleware::from_fn_with_state(app_state.clone(), jwt::auth))
        .with_state(app_state)
}
