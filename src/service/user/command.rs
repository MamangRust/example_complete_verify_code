use crate::{
    abstract_trait::{DynUserCommandRepository, UserCommandServiceTrait},
    domain::{
        request::{CreateUserRequest, RegisterRequest, UpdateUserRequest},
        response::{ApiResponse, UserResponse, UserResponseDeleteAt},
    },
    errors::ServiceError,
};
use async_trait::async_trait;

use tracing::{error, info};

pub struct UserCommandService {
    pub command: DynUserCommandRepository,
}

impl UserCommandService {
    pub fn new(command: DynUserCommandRepository) -> Self {
        Self { command }
    }
}

#[async_trait]
impl UserCommandServiceTrait for UserCommandService {
    async fn create_user(
        &self,
        req: &RegisterRequest,
    ) -> Result<ApiResponse<UserResponse>, ServiceError> {
        info!("🏗️ Creating new user: {}", req.email);

        let create_req = CreateUserRequest {
            firstname: req.firstname.clone(),
            lastname: req.lastname.clone(),
            email: req.email.clone(),
            password: req.password.clone(),
            confirm_password: req.confirm_password.clone(),
            is_verified: true,
            verification_code: "".to_string(),
        };

        let user_model = self.command.create_user(&create_req).await.map_err(|e| {
            error!("❌ Failed to create user '{}': {:?}", req.email, e);
            ServiceError::Repo(e)
        })?;

        let response = UserResponse::from(user_model);

        info!(
            "✅ User created successfully: {} (ID: {})",
            response.email, response.id
        );

        Ok(ApiResponse {
            status: "success".to_string(),
            message: "User created successfully".to_string(),
            data: response,
        })
    }

    async fn update_user(
        &self,
        req: &UpdateUserRequest,
    ) -> Result<ApiResponse<UserResponse>, ServiceError> {
        info!("✏️ Updating user: {}", req.email);

        let user_model = self.command.update_user(req).await.map_err(|e| {
            error!("❌ Failed to update user '{}': {:?}", req.email, e);
            ServiceError::Repo(e)
        })?;

        let response = UserResponse::from(user_model);

        info!("✅ User updated: {} (ID: {})", response.email, response.id);

        Ok(ApiResponse {
            status: "success".to_string(),
            message: "User updated successfully".to_string(),
            data: response,
        })
    }

    async fn trash_user(&self, id: i32) -> Result<ApiResponse<UserResponseDeleteAt>, ServiceError> {
        info!("🗑️ Soft deleting user with ID: {}", id);

        let user_model = self.command.trash_user(id).await.map_err(|e| {
            error!("❌ Failed to soft delete user ID {}: {:?}", id, e);
            ServiceError::Repo(e)
        })?;

        let response = UserResponseDeleteAt::from(user_model);

        info!("✅ User soft deleted: {} (ID: {})", response.email, id);

        Ok(ApiResponse {
            status: "success".to_string(),
            message: "User moved to trash successfully".to_string(),
            data: response,
        })
    }

    async fn restore_user(&self, id: i32) -> Result<ApiResponse<UserResponse>, ServiceError> {
        info!("🔄 Restoring user with ID: {}", id);

        let user_model = self.command.restore_user(id).await.map_err(|e| {
            error!("❌ Failed to restore user ID {}: {:?}", id, e);
            ServiceError::Repo(e)
        })?;

        let response = UserResponse::from(user_model);

        info!("✅ User restored: {} (ID: {})", response.email, id);

        Ok(ApiResponse {
            status: "success".to_string(),
            message: "User restored successfully".to_string(),
            data: response,
        })
    }

    async fn delete_user(&self, id: i32) -> Result<ApiResponse<()>, ServiceError> {
        info!("💀 Permanently deleting user with ID: {}", id);

        self.command.delete_user(id).await.map_err(|e| {
            error!("❌ Failed to permanently delete user ID {}: {:?}", id, e);
            ServiceError::Repo(e)
        })?;

        info!("✅ User permanently deleted: {}", id);

        Ok(ApiResponse {
            status: "success".to_string(),
            message: "User deleted permanently".to_string(),
            data: (),
        })
    }

    async fn restore_all_user(&self) -> Result<ApiResponse<()>, ServiceError> {
        info!("🔄 Restoring all soft-deleted users");

        self.command.restore_all_user().await.map_err(|e| {
            error!("❌ Failed to restore all users: {:?}", e);
            ServiceError::Repo(e)
        })?;

        info!("✅ All users restored successfully");

        Ok(ApiResponse {
            status: "success".to_string(),
            message: "All users restored successfully".to_string(),
            data: (),
        })
    }

    async fn delete_all_user(&self) -> Result<ApiResponse<()>, ServiceError> {
        info!("💀 Permanently deleting all users");

        self.command.delete_all_user().await.map_err(|e| {
            error!("❌ Failed to delete all users: {:?}", e);
            ServiceError::Repo(e)
        })?;

        info!("✅ All users deleted permanently");

        Ok(ApiResponse {
            status: "success".to_string(),
            message: "All users deleted permanently".to_string(),
            data: (),
        })
    }
}
