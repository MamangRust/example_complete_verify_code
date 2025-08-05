use crate::{errors::ErrorResponse, state::AppState};
use axum::{
    Json,
    body::Body,
    extract::State,
    http::{Request, StatusCode},
    middleware::Next,
    response::IntoResponse,
};

use std::sync::Arc;

pub async fn required_admin_or_merchant(
    State(data): State<Arc<AppState>>,
    req: Request<Body>,
    next: Next,
) -> Result<impl IntoResponse, (StatusCode, Json<ErrorResponse>)> {
    let user_id = match req.extensions().get::<i32>() {
        Some(user_id) => *user_id,
        None => {
            return Err((
                StatusCode::UNAUTHORIZED,
                Json(ErrorResponse {
                    status: "fail".to_string(),
                    message: "User ID not found in request.".to_string(),
                }),
            ));
        }
    };

    let role_service = &data.di_container.role_service.query;
    let roles = match role_service.find_by_user_id(user_id).await {
        Ok(resp) => resp.data,
        Err(_) => {
            return Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse {
                    status: "error".to_string(),
                    message: "Failed to fetch user roles".to_string(),
                }),
            ));
        }
    };

    let required_roles = ["admin", "merchant"];
    let has_permission = roles.iter().any(|r| {
        required_roles
            .iter()
            .any(|&required_role| r.name.to_lowercase() == required_role)
    });

    if !has_permission {
        return Err((
            StatusCode::FORBIDDEN,
            Json(ErrorResponse {
                status: "fail".to_string(),
                message: "You don't have permission to access this resource. Required roles: Admin or Merchant".to_string(),
            }),
        ));
    }

    Ok(next.run(req).await)
}
