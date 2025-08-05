use crate::{
    abstract_trait::{DynRoleCommandRepository, RoleCommandServiceTrait},
    domain::{
        request::{CreateRoleRequest, UpdateRoleRequest},
        response::{ApiResponse, RoleResponse, RoleResponseDeleteAt},
    },
    errors::ServiceError,
};
use async_trait::async_trait;

use tracing::{error, info};

pub struct RoleCommandService {
    pub command: DynRoleCommandRepository,
}

impl RoleCommandService {
    pub fn new(command: DynRoleCommandRepository) -> Self {
        Self { command }
    }
}

#[async_trait]
impl RoleCommandServiceTrait for RoleCommandService {
    async fn create_role(
        &self,
        role: &CreateRoleRequest,
    ) -> Result<ApiResponse<RoleResponse>, ServiceError> {
        info!("🏗️ Creating new role: {}", role.name);

        let role_model = self.command.create_role(role).await.map_err(|e| {
            error!("❌ Failed to create role '{}': {:?}", role.name, e);
            ServiceError::Repo(e)
        })?;

        let response = RoleResponse::from(role_model);

        info!(
            "✅ Role created successfully: {} (ID: {})",
            response.name, response.id
        );

        Ok(ApiResponse {
            status: "success".to_string(),
            message: "Role created successfully".to_string(),
            data: response,
        })
    }

    async fn update_role(
        &self,
        role: &UpdateRoleRequest,
    ) -> Result<ApiResponse<RoleResponse>, ServiceError> {
        info!("✏️ Updating role with ID: {}", role.id);

        let role_model = self.command.update_role(role).await.map_err(|e| {
            error!("❌ Failed to update role ID {}: {:?}", role.id, e);
            ServiceError::Repo(e)
        })?;

        let response = RoleResponse::from(role_model);

        Ok(ApiResponse {
            status: "success".to_string(),
            message: "Role updated successfully".to_string(),
            data: response,
        })
    }

    async fn trash_role(
        &self,
        role_id: i32,
    ) -> Result<ApiResponse<RoleResponseDeleteAt>, ServiceError> {
        info!("🗑️ Soft deleting role with ID: {}", role_id);

        let role_model = self.command.trash_role(role_id).await.map_err(|e| {
            error!("❌ Failed to soft delete role ID {}: {:?}", role_id, e);
            ServiceError::Repo(e)
        })?;

        let response = RoleResponseDeleteAt::from(role_model);

        Ok(ApiResponse {
            status: "success".to_string(),
            message: "Role moved to trash successfully".to_string(),
            data: response,
        })
    }

    async fn restore_role(&self, role_id: i32) -> Result<ApiResponse<RoleResponse>, ServiceError> {
        info!("🔄 Restoring role with ID: {}", role_id);

        let role_model = self.command.restore_role(role_id).await.map_err(|e| {
            error!("❌ Failed to restore role ID {}: {:?}", role_id, e);
            ServiceError::Repo(e)
        })?;

        let response = RoleResponse::from(role_model);

        info!("✅ Role restored: {} (ID: {})", response.name, role_id);

        Ok(ApiResponse {
            status: "success".to_string(),
            message: "Role restored successfully".to_string(),
            data: response,
        })
    }

    async fn delete_ole(&self, role_id: i32) -> Result<ApiResponse<()>, ServiceError> {
        info!("💀 Permanently deleting role with ID: {}", role_id);

        self.command.delete_role(role_id).await.map_err(|e| {
            error!(
                "❌ Failed to permanently delete role ID {}: {:?}",
                role_id, e
            );
            ServiceError::Repo(e)
        })?;

        info!("✅ Role permanently deleted: {}", role_id);

        Ok(ApiResponse {
            status: "success".to_string(),
            message: "Role deleted permanently".to_string(),
            data: (),
        })
    }

    async fn restore_all_role(&self) -> Result<ApiResponse<()>, ServiceError> {
        info!("🔄 Restoring all soft-deleted roles");

        self.command.restore_all_role().await.map_err(|e| {
            error!("❌ Failed to restore all roles: {:?}", e);
            ServiceError::Repo(e)
        })?;

        info!("✅ All roles restored successfully");

        Ok(ApiResponse {
            status: "success".to_string(),
            message: "All roles restored successfully".to_string(),
            data: (),
        })
    }

    async fn delete_all_role(&self) -> Result<ApiResponse<()>, ServiceError> {
        info!("💀 Permanently deleting all roles");

        self.command.delete_all_role().await.map_err(|e| {
            error!("❌ Failed to delete all roles: {:?}", e);
            ServiceError::Repo(e)
        })?;

        info!("✅ All roles deleted permanently");

        Ok(ApiResponse {
            status: "success".to_string(),
            message: "All roles deleted permanently".to_string(),
            data: (),
        })
    }
}
