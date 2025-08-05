use crate::{
    abstract_trait::{DynHashing, DynTokenService, DynUserQueryRepository, LoginServiceTrait},
    domain::{
        request::LoginRequest,
        response::{ApiResponse, TokenResponse},
    },
    errors::ServiceError,
};
use async_trait::async_trait;
use tracing::{error, info};

pub struct LoginService {
    hash: DynHashing,
    token: DynTokenService,
    query: DynUserQueryRepository,
}

impl LoginService {
    pub fn new(hash: DynHashing, token: DynTokenService, query: DynUserQueryRepository) -> Self {
        Self { hash, token, query }
    }
}

#[async_trait]
impl LoginServiceTrait for LoginService {
    async fn login(
        &self,
        request: &LoginRequest,
    ) -> Result<ApiResponse<TokenResponse>, ServiceError> {
        let email = &request.email;
        let password = &request.password;

        info!("🔐 Attempting login for email: {}", email);

        let user = match self.query.find_by_email_and_verify(email).await {
            Ok(Some(user)) => user,
            Ok(None) => {
                error!("❌ User not found or not verified: {}", email);
                return Err(ServiceError::Custom("user not verified".to_string()));
            }
            Err(err) => {
                error!("❌ Failed to query user: {}", err);
                return Err(ServiceError::Repo(err));
            }
        };

        match self.hash.compare_password(&user.password, password).await {
            Ok(_) => {
                info!("🔐 Password matched for user: {}", email);
            }
            Err(_) => {
                error!("❌ Invalid password for user: {}", email);
                return Err(ServiceError::InvalidCredentials);
            }
        }

        let access_token = self
            .token
            .create_access_token(user.user_id)
            .await
            .map_err(|e| {
                error!("❌ Failed to generate access token: {:?}", e);
                e
            })?;

        let refresh_token = self
            .token
            .create_refresh_token(user.user_id)
            .await
            .map_err(|e| {
                error!("❌ Failed to generate refresh token: {:?}", e);
                e
            })?;

        let token = TokenResponse {
            access_token,
            refresh_token,
        };

        info!("✅ Login successful for email: {}", email);

        let response = ApiResponse {
            status: "success".to_string(),
            message: "login successfully".to_string(),
            data: token,
        };

        Ok(response)
    }
}
