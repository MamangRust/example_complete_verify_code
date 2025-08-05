use crate::{
    abstract_trait::{
        DynJwtService, DynRefreshTokenCommandRepository, DynTokenService, DynUserQueryRepository,
        IdentityServiceTrait,
    },
    domain::{
        request::UpdateRefreshToken,
        response::{ApiResponse, TokenResponse, UserResponse, to_user_response},
    },
    errors::ServiceError,
};
use async_trait::async_trait;
use tracing::{error, info};

pub struct IdentityService {
    pub refresh_token_command: DynRefreshTokenCommandRepository,
    pub token: DynJwtService,
    pub token_service: DynTokenService,
    pub user_query: DynUserQueryRepository,
}

impl IdentityService {
    pub fn new(
        refresh_token_command: DynRefreshTokenCommandRepository,
        token: DynJwtService,
        token_service: DynTokenService,
        user_query: DynUserQueryRepository,
    ) -> Self {
        Self {
            refresh_token_command,
            token,
            token_service,
            user_query,
        }
    }
}

#[async_trait]
impl IdentityServiceTrait for IdentityService {
    async fn refresh_token(&self, token: &str) -> Result<ApiResponse<TokenResponse>, ServiceError> {
        info!("🔄 Attempting to refresh token");

        let user_id = match self.token.verify_token(token, "refresh") {
            Ok(uid) => uid,
            Err(ServiceError::TokenExpired) => {
                let _ = self
                    .refresh_token_command
                    .delete_token(token.to_string())
                    .await;
                return Err(ServiceError::TokenExpired);
            }
            Err(e) => {
                error!("❌ Invalid token: {:?}", e);
                return Err(ServiceError::Internal("invalid token".to_string()));
            }
        };

        if let Err(e) = self
            .refresh_token_command
            .delete_token(token.to_string())
            .await
        {
            error!("❌ Failed to delete old refresh token: {:?}", e);
        }

        let access_token = self
            .token_service
            .create_access_token(user_id as i32)
            .await
            .map_err(|e| {
                error!("❌ Failed to generate access token: {:?}", e);
                e
            })?;

        let refresh_token = self
            .token_service
            .create_refresh_token(user_id as i32)
            .await
            .map_err(|e| {
                error!("❌ Failed to generate refresh token: {:?}", e);
                e
            })?;

        let expiry = chrono::Utc::now() + chrono::Duration::hours(24);

        let update_req = &UpdateRefreshToken {
            user_id: user_id as i32,
            token: refresh_token.clone(),
            expired_date: expiry.naive_utc().to_string(),
        };

        if let Err(e) = self.refresh_token_command.update(update_req).await {
            error!("❌ Failed to update refresh token: {:?}", e);
            return Err(ServiceError::Internal(
                "Failed to update refresh token".into(),
            ));
        }

        Ok(ApiResponse {
            status: "success".into(),
            message: "token refreshed".into(),
            data: TokenResponse {
                access_token,
                refresh_token,
            },
        })
    }
    async fn get_me(&self, id: i32) -> Result<ApiResponse<Option<UserResponse>>, ServiceError> {
        info!("👤 Fetching user from token");

        let user = self.user_query.find_by_id(id).await.map_err(|err| {
            error!("❌ Failed to fetch user from DB: {:?}", err);
            ServiceError::Repo(err)
        })?;

        let user_response = to_user_response(user);

        Ok(ApiResponse {
            status: "success".into(),
            message: "user fetched successfully".into(),
            data: user_response,
        })
    }
}
