use chrono::{Duration, Utc};

use crate::{
    abstract_trait::{
        DynEmailService, DynResetTokenCommandRepository, DynResetTokenQueryRepository,
        DynUserCommandRepository, DynUserQueryRepository, PasswordServiceTrait,
    },
    domain::{
        request::{CreateResetPasswordRequest, CreateResetTokenRequest, EmailRequest},
        response::ApiResponse,
    },
    errors::ServiceError,
    model::ResetTokenModel,
    utils::{EmailTemplate, generate_random_string},
};
use async_trait::async_trait;
use tracing::{error, info};

pub struct PasswordResetService {
    pub reset_token_query: DynResetTokenQueryRepository,
    pub reset_token_command: DynResetTokenCommandRepository,
    pub user_query: DynUserQueryRepository,
    pub user_command: DynUserCommandRepository,
    pub email_service: DynEmailService,
}

impl PasswordResetService {
    pub fn new(
        reset_token_query: DynResetTokenQueryRepository,
        reset_token_command: DynResetTokenCommandRepository,
        user_query: DynUserQueryRepository,
        user_command: DynUserCommandRepository,
        email_service: DynEmailService,
    ) -> Self {
        Self {
            reset_token_command,
            reset_token_query,
            user_command,
            user_query,
            email_service,
        }
    }
}

#[async_trait]
impl PasswordServiceTrait for PasswordResetService {
    async fn forgot(&self, email: &str) -> Result<ApiResponse<bool>, ServiceError> {
        tracing::info!("🔐 Attempting forgot password for email: {}", email);

        let user = self
            .user_query
            .find_by_email(email)
            .await
            .map_err(ServiceError::Repo)?
            .ok_or_else(|| ServiceError::Custom("User not found".to_string()))?;

        let random_token = match generate_random_string(10) {
            Ok(token) => token,
            Err(err) => {
                error!("❌ Failed to generate reset token: {:?}", err);
                return Err(ServiceError::Internal("Failed to generate token".into()));
            }
        };

        let reset_token = random_token.clone();

        let expires_at = (Utc::now() + Duration::hours(24)).naive_utc();

        let request_token = &CreateResetTokenRequest {
            user_id: user.user_id,
            reset_token: reset_token.clone(),
            expired_at: expires_at.to_string(),
        };

        self.reset_token_command
            .create_reset_token(request_token)
            .await
            .map_err(ServiceError::Repo)?;

        let template = EmailTemplate {
            title: "Reset Your Password",
            message: "Click the button below to reset your password.",
            button: "Reset Password",
            link: format!(
                "https://sanedge.example.com/reset-password?token={}",
                reset_token.clone()
            ),
        };

        let email_req = EmailRequest {
            to: user.email,
            subject: "Password Reset Request".into(),
            data: template,
        };

        let responsd = ApiResponse {
            status: "success".to_string(),
            message: "success reset password".to_string(),
            data: true,
        };

        if let Err(err) = self.email_service.send(&email_req).await {
            error!("❌ Failed to send success verification email: {:?}", err);
            return Err(ServiceError::Internal("Failed to send email".into()));
        }

        Ok(responsd)
    }

    async fn reset_password(
        &self,
        data: &CreateResetPasswordRequest,
    ) -> Result<ApiResponse<bool>, ServiceError> {
        let reset_token = &data.reset_token;
        info!(
            "🔁 Attempting to reset password using token: {}",
            reset_token
        );

        let reset_token_model: ResetTokenModel =
            match self.reset_token_query.find_by_token(reset_token).await {
                Ok(Some(model)) => model,
                Ok(None) => {
                    error!("❌ Reset token not found: {}", reset_token);
                    return Err(ServiceError::Custom("reset token not found".into()));
                }
                Err(err) => {
                    error!("❌ Error querying reset token: {:?}", err);
                    return Err(ServiceError::Repo(err));
                }
            };

        if data.password != data.confirm_password {
            error!("❌ Password and confirm password do not match");
            return Err(ServiceError::Custom(
                "password and confirm password do not match".into(),
            ));
        }

        match self
            .user_command
            .update_password(reset_token_model.user_id, &data.password)
            .await
        {
            Ok(_) => info!(
                "🔒 Password updated for user ID {}",
                reset_token_model.user_id
            ),
            Err(err) => {
                error!("❌ Failed to update password: {:?}", err);
                return Err(ServiceError::Repo(err));
            }
        }

        if let Err(err) = self
            .reset_token_command
            .delete_reset_token(reset_token_model.user_id)
            .await
        {
            error!("⚠️ Failed to delete reset token after use: {:?}", err);
        }

        info!(
            "✅ Password reset successful for user ID {}",
            reset_token_model.user_id
        );

        Ok(ApiResponse {
            status: "success".to_string(),
            message: "password reset successfully".to_string(),
            data: true,
        })
    }

    async fn verify_code(&self, code: &str) -> Result<ApiResponse<bool>, ServiceError> {
        info!("🔍 Verifying code: {}  ", code);

        let user = match self.user_query.find_verify_code(code).await {
            Ok(Some(user)) => user,
            Ok(None) => {
                error!("❌ Verification code not found: {}", code);
                return Err(ServiceError::Custom("invalid verification code".into()));
            }
            Err(err) => {
                error!("❌ Failed to query verification code: {:?}", err);
                return Err(ServiceError::Repo(err));
            }
        };

        if let Err(err) = self.user_command.update_isverifed(user.user_id, true).await {
            error!("❌ Failed to update user verification: {:?}", err);
            return Err(ServiceError::Repo(err));
        }

        let email_data = EmailTemplate {
            title: "Verification Success",
            message: "Your account has been successfully verified. Click the button below to view or manage your card.",
            button: "Go to Dashboard",
            link: "https://sanedge.example.com/card/create".to_string(),
        };

        let email_req = EmailRequest {
            to: user.email.clone(),
            subject: "Email Verification Success".to_string(),
            data: email_data,
        };

        if let Err(err) = self.email_service.send(&email_req).await {
            error!("❌ Failed to send success verification email: {:?}", err);
            return Err(ServiceError::Internal("Failed to send email".into()));
        }

        info!("✅ Code verified and email sent for user: {}", user.email);

        Ok(ApiResponse {
            status: "success".into(),
            message: "account verified".into(),
            data: true,
        })
    }
}
