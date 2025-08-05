use crate::{
    domain::{
        request::{CreateResetPasswordRequest, LoginRequest, RegisterRequest},
        response::{ApiResponse, TokenResponse, UserResponse},
    },
    errors::ServiceError,
};
use anyhow::Result;
use async_trait::async_trait;
use std::sync::Arc;

pub type DynRegisterService = Arc<dyn RegisterServiceTrait + Send + Sync>;
pub type DynLoginService = Arc<dyn LoginServiceTrait + Send + Sync>;
pub type DynIdentityService = Arc<dyn IdentityServiceTrait + Send + Sync>;
pub type DynPasswordResetService = Arc<dyn PasswordServiceTrait + Send + Sync>;
pub type DynTokenService = Arc<dyn TokenServiceTrait + Send + Sync>;

#[async_trait]
pub trait RegisterServiceTrait {
    async fn register(
        &self,
        register_request: &RegisterRequest,
    ) -> Result<ApiResponse<UserResponse>, ServiceError>;
}

#[async_trait]
pub trait LoginServiceTrait {
    async fn login(
        &self,
        request: &LoginRequest,
    ) -> Result<ApiResponse<TokenResponse>, ServiceError>;
}

#[async_trait]
pub trait IdentityServiceTrait {
    async fn refresh_token(&self, token: &str) -> Result<ApiResponse<TokenResponse>, ServiceError>;
    async fn get_me(&self, id: i32) -> Result<ApiResponse<Option<UserResponse>>, ServiceError>;
}

#[async_trait]
pub trait PasswordServiceTrait {
    async fn forgot(&self, email: &str) -> Result<ApiResponse<bool>, ServiceError>;
    async fn reset_password(
        &self,
        data: &CreateResetPasswordRequest,
    ) -> Result<ApiResponse<bool>, ServiceError>;
    async fn verify_code(&self, code: &str) -> Result<ApiResponse<bool>, ServiceError>;
}

#[async_trait]
pub trait TokenServiceTrait {
    async fn create_access_token(&self, id: i32) -> Result<String, ServiceError>;
    async fn create_refresh_token(&self, id: i32) -> Result<String, ServiceError>;
}
