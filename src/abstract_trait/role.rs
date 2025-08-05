use crate::{
    domain::{
        request::{CreateRoleRequest, FindAllRole, UpdateRoleRequest},
        response::{ApiResponse, ApiResponsePagination, RoleResponse, RoleResponseDeleteAt},
    },
    errors::{RepositoryError, ServiceError},
    model::RoleModel,
};
use anyhow::Result;
use async_trait::async_trait;
use std::sync::Arc;

pub type DynRoleQueryRepository = Arc<dyn RoleQueryRepositoryTrait + Send + Sync>;
pub type DynRoleQueryService = Arc<dyn RoleQueryServiceTrait + Send + Sync>;

pub type DynRoleCommandRepository = Arc<dyn RoleCommandRepositoryTrait + Send + Sync>;
pub type DynRoleCommandService = Arc<dyn RoleCommandServiceTrait + Send + Sync>;

#[async_trait]
pub trait RoleQueryRepositoryTrait {
    async fn find_all(&self, req: &FindAllRole) -> Result<(Vec<RoleModel>, i64), RepositoryError>;
    async fn find_active(
        &self,
        req: &FindAllRole,
    ) -> Result<(Vec<RoleModel>, i64), RepositoryError>;
    async fn find_trashed(
        &self,
        req: &FindAllRole,
    ) -> Result<(Vec<RoleModel>, i64), RepositoryError>;
    async fn find_by_id(&self, id: i32) -> Result<Option<RoleModel>, RepositoryError>;
    async fn find_by_name(&self, name: &str) -> Result<Option<RoleModel>, RepositoryError>;
    async fn find_by_user_id(&self, user_id: i32) -> Result<Vec<RoleModel>, RepositoryError>;
}

#[async_trait]
pub trait RoleCommandRepositoryTrait {
    async fn create_role(&self, role: &CreateRoleRequest) -> Result<RoleModel, RepositoryError>;
    async fn update_role(&self, role: &UpdateRoleRequest) -> Result<RoleModel, RepositoryError>;
    async fn trash_role(&self, role_id: i32) -> Result<RoleModel, RepositoryError>;
    async fn restore_role(&self, role_id: i32) -> Result<RoleModel, RepositoryError>;
    async fn delete_role(&self, role_id: i32) -> Result<(), RepositoryError>;
    async fn restore_all_role(&self) -> Result<(), RepositoryError>;
    async fn delete_all_role(&self) -> Result<(), RepositoryError>;
}

#[async_trait]
pub trait RoleQueryServiceTrait {
    async fn find_all(
        &self,
        req: &FindAllRole,
    ) -> Result<ApiResponsePagination<Vec<RoleResponse>>, ServiceError>;
    async fn find_active(
        &self,
        req: &FindAllRole,
    ) -> Result<ApiResponsePagination<Vec<RoleResponse>>, ServiceError>;
    async fn find_trashed(
        &self,
        req: &FindAllRole,
    ) -> Result<ApiResponsePagination<Vec<RoleResponseDeleteAt>>, ServiceError>;
    async fn find_by_id(&self, id: i32) -> Result<ApiResponse<RoleResponse>, ServiceError>;
    async fn find_by_user_id(
        &self,
        user_id: i32,
    ) -> Result<ApiResponse<Vec<RoleResponse>>, ServiceError>;
}

#[async_trait]
pub trait RoleCommandServiceTrait {
    async fn create_role(
        &self,
        role: &CreateRoleRequest,
    ) -> Result<ApiResponse<RoleResponse>, ServiceError>;
    async fn update_role(
        &self,
        role: &UpdateRoleRequest,
    ) -> Result<ApiResponse<RoleResponse>, ServiceError>;
    async fn trash_role(
        &self,
        role_id: i32,
    ) -> Result<ApiResponse<RoleResponseDeleteAt>, ServiceError>;
    async fn restore_role(&self, role_id: i32) -> Result<ApiResponse<RoleResponse>, ServiceError>;
    async fn delete_ole(&self, role_id: i32) -> Result<ApiResponse<()>, ServiceError>;
    async fn restore_all_role(&self) -> Result<ApiResponse<()>, ServiceError>;
    async fn delete_all_role(&self) -> Result<ApiResponse<()>, ServiceError>;
}
