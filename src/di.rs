use std::sync::Arc;

use crate::{
    abstract_trait::{DynEmailService, DynHashing, DynJwtService, DynUserRoleCommandRepository},
    config::{Config, ConnectionPool},
    repository::{
        RefreshTokenRepository, ResetTokenRepository, RoleRepository, UserRepository,
        UserRoleRepository,
    },
    service::{AuthService, AuthServiceDeps, EmailService, RoleService, UserService},
};

#[derive(Clone)]
pub struct DependenciesInject {
    pub auth_service: AuthService,
    pub role_service: RoleService,
    pub user_service: UserService,
}

impl DependenciesInject {
    pub async fn new(
        pool: ConnectionPool,
        hash: DynHashing,
        jwt_config: DynJwtService,
        config: Config,
    ) -> Self {
        let refresh_token = RefreshTokenRepository::new(pool.clone());
        let reset_token = ResetTokenRepository::new(pool.clone());
        let user_role =
            Arc::new(UserRoleRepository::new(pool.clone())) as DynUserRoleCommandRepository;

        let user_repository = UserRepository::new(pool.clone());
        let role_repository = RoleRepository::new(pool.clone());

        let user_service = UserService::new(
            user_repository.query.clone(),
            user_repository.command.clone(),
        );

        let email_service = Arc::new(
            EmailService::new(
                &config.smtp_username,
                &config.smtp_password,
                &config.smtp_host,
                config.smtp_port,
            )
            .await,
        ) as DynEmailService;

        let auth_deps = AuthServiceDeps {
            email: email_service,
            hash,
            jwt: jwt_config,
            role: role_repository.clone().query,
            user_role,
            reset_query: reset_token.query,
            reset_command: reset_token.command,
            user_query: user_repository.query,
            user_command: user_repository.command,
            refresh_command: refresh_token.command,
        };

        let auth_service = AuthService::new(auth_deps);

        let role_service = RoleService::new(role_repository.clone().query, role_repository.command);

        Self {
            auth_service,
            role_service,
            user_service,
        }
    }
}
