mod forgot;
mod identity;
mod login;
mod register;
mod token;

use self::forgot::PasswordResetService;
use self::identity::IdentityService;
use self::login::LoginService;
use self::register::RegisterService;
use self::token::TokenService;
use crate::abstract_trait::{
    DynEmailService, DynHashing, DynIdentityService, DynJwtService, DynLoginService,
    DynPasswordResetService, DynRefreshTokenCommandRepository, DynRegisterService,
    DynResetTokenCommandRepository, DynResetTokenQueryRepository, DynRoleQueryRepository,
    DynTokenService, DynUserCommandRepository, DynUserQueryRepository,
    DynUserRoleCommandRepository,
};
use std::sync::Arc;

#[derive(Clone)]
pub struct AuthService {
    pub passreset: DynPasswordResetService,
    pub identity: DynIdentityService,
    pub login: DynLoginService,
    pub register: DynRegisterService,
    pub token: DynTokenService,
}

#[derive(Clone)]
pub struct AuthServiceDeps {
    pub email: DynEmailService,
    pub hash: DynHashing,
    pub jwt: DynJwtService,
    pub role: DynRoleQueryRepository,
    pub user_role: DynUserRoleCommandRepository,
    pub reset_query: DynResetTokenQueryRepository,
    pub reset_command: DynResetTokenCommandRepository,
    pub user_query: DynUserQueryRepository,
    pub user_command: DynUserCommandRepository,
    pub refresh_command: DynRefreshTokenCommandRepository,
}

impl AuthService {
    pub fn new(deps: AuthServiceDeps) -> Self {
        let token = Arc::new(TokenService::new(
            deps.jwt.clone(),
            deps.refresh_command.clone(),
        )) as DynTokenService;

        let passreset = Arc::new(PasswordResetService::new(
            deps.reset_query.clone(),
            deps.reset_command.clone(),
            deps.user_query.clone(),
            deps.user_command.clone(),
            deps.email.clone(),
        )) as DynPasswordResetService;

        let identity = Arc::new(IdentityService::new(
            deps.refresh_command.clone(),
            deps.jwt.clone(),
            token.clone(),
            deps.user_query.clone(),
        )) as DynIdentityService;

        let login = Arc::new(LoginService::new(
            deps.hash.clone(),
            token.clone(),
            deps.user_query.clone(),
        )) as DynLoginService;

        let register = Arc::new(RegisterService::new(
            deps.user_query.clone(),
            deps.user_command.clone(),
            deps.role.clone(),
            deps.user_role.clone(),
            deps.email.clone(),
            deps.hash.clone(),
        )) as DynRegisterService;

        Self {
            passreset,
            identity,
            login,
            register,
            token,
        }
    }
}
