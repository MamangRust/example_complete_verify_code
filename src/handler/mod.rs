mod auth;
mod role;
mod user;

use crate::state::AppState;
use anyhow::Result;
use std::sync::Arc;
use tokio::net::TcpListener;
use utoipa::{Modify, OpenApi, openapi::security::SecurityScheme};
use utoipa_axum::router::OpenApiRouter;
use utoipa_swagger_ui::SwaggerUi;

pub use self::auth::auth_routes;
pub use self::role::roles_routes;
pub use self::user::users_routes;

#[derive(OpenApi)]
#[openapi(
    paths(
        auth::login_user_handler,
        auth::get_me_handler,
        auth::register_user_handler,
        auth::verify_code_handler,
        auth::forgot_password_handler,
        auth::reset_password_handler,
        auth::refresh_token_handler,

        user::get_users,
        user::get_active_users,
        user::get_trashed_users,
        user::get_user,
        user::create_user,
        user::update_user,
        user::trash_user_handler,
        user::restore_user_handler,
        user::delete_user,
        user::restore_all_user_handler,
        user::delete_all_user_handler,

        role::get_roles,
        role::get_active_roles,
        role::get_trashed_roles,
        role::get_role,
        role::create_role,
        role::update_role,
        role::trash_role_handler,
        role::restore_role_handler,
        role::delete_role,
        role::restore_all_role_handler,
        role::delete_all_role_handler,
    ),
    modifiers(&SecurityAddon),
    tags(
        (name = "Auth", description = "Authentication endpoints"),
        (name = "Role", description = "Role endpoints"),
        (name = "User", description = "User endpoints")
    )
)]
struct ApiDoc;

struct SecurityAddon;

impl Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        let components = openapi.components.as_mut().unwrap();

        components.add_security_scheme(
            "bearer_auth",
            SecurityScheme::Http(utoipa::openapi::security::Http::new(
                utoipa::openapi::security::HttpAuthScheme::Bearer,
            )),
        );
    }
}

pub struct AppRouter;

impl AppRouter {
    pub async fn serve(port: u16, app_state: AppState) -> Result<()> {
        let shared_state = Arc::new(app_state);

        let (router, api) = OpenApiRouter::with_openapi(ApiDoc::openapi())
            .merge(auth_routes(shared_state.clone()))
            .merge(users_routes(shared_state.clone()))
            .merge(roles_routes(shared_state.clone()))
            .split_for_parts();

        let app =
            router.merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", api.clone()));

        let addr = format!("0.0.0.0:{port}");
        let listener = TcpListener::bind(&addr).await?;

        println!("Server running on http://{}", listener.local_addr()?);
        println!("API Documentation available at:");
        println!("- Swagger UI: http://localhost:{port}/swagger-ui");

        axum::serve(listener, app).await?;
        Ok(())
    }
}
