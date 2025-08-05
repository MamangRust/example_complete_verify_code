use crate::{
    abstract_trait::{DynRoleQueryRepository, RoleQueryServiceTrait},
    domain::{
        request::FindAllRole,
        response::{
            ApiResponse, ApiResponsePagination, Pagination, RoleResponse, RoleResponseDeleteAt,
        },
    },
    errors::ServiceError,
};
use async_trait::async_trait;

use tracing::{error, info};

pub struct RoleQueryService {
    pub query: DynRoleQueryRepository,
}

impl RoleQueryService {
    pub fn new(query: DynRoleQueryRepository) -> Self {
        Self { query }
    }
}

#[async_trait]
impl RoleQueryServiceTrait for RoleQueryService {
    async fn find_all(
        &self,
        req: &FindAllRole,
    ) -> Result<ApiResponsePagination<Vec<RoleResponse>>, ServiceError> {
        info!(
            "🔍 Finding all roles | Page: {}, Size: {}, Search: '{}'",
            req.page, req.page_size, req.search
        );

        let (roles, total) = self.query.find_all(req).await.map_err(|e| {
            error!("❌ Failed to fetch all roles: {:?}", e);
            ServiceError::Repo(e)
        })?;

        let data: Vec<RoleResponse> = roles.into_iter().map(RoleResponse::from).collect();

        let total_pages = ((total - 1) / req.page_size as i64) + 1;

        let pagination = Pagination {
            page: req.page,
            page_size: req.page_size,
            total_items: total,
            total_pages: total_pages as i32,
        };

        info!("✅ Found {} roles (total: {})", data.len(), total);

        Ok(ApiResponsePagination {
            status: "success".to_string(),
            message: "Roles retrieved successfully".to_string(),
            data,
            pagination,
        })
    }

    async fn find_active(
        &self,
        req: &FindAllRole,
    ) -> Result<ApiResponsePagination<Vec<RoleResponse>>, ServiceError> {
        info!(
            "🟢 Finding active roles | Page: {}, Size: {}, Search: '{}'",
            req.page, req.page_size, req.search
        );

        let (roles, total) = self.query.find_active(req).await.map_err(|e| {
            error!("❌ Failed to fetch active roles: {:?}", e);
            ServiceError::Repo(e)
        })?;

        let data: Vec<RoleResponse> = roles.into_iter().map(RoleResponse::from).collect();

        let total_pages = ((total - 1) / req.page_size as i64) + 1;

        let pagination = Pagination {
            page: req.page,
            page_size: req.page_size,
            total_items: total,
            total_pages: total_pages as i32,
        };

        info!("✅ Found {} active roles (total: {})", data.len(), total);

        Ok(ApiResponsePagination {
            status: "success".to_string(),
            message: "Active roles retrieved successfully".to_string(),
            data,
            pagination,
        })
    }

    async fn find_trashed(
        &self,
        req: &FindAllRole,
    ) -> Result<ApiResponsePagination<Vec<RoleResponseDeleteAt>>, ServiceError> {
        info!(
            "🗑️ Finding trashed roles | Page: {}, Size: {}, Search: '{}'",
            req.page, req.page_size, req.search
        );

        let (roles, total) = self.query.find_trashed(req).await.map_err(|e| {
            error!("❌ Failed to fetch trashed roles: {:?}", e);
            ServiceError::Repo(e)
        })?;

        let data: Vec<RoleResponseDeleteAt> =
            roles.into_iter().map(RoleResponseDeleteAt::from).collect();

        let total_pages = ((total - 1) / req.page_size as i64) + 1;

        let pagination = Pagination {
            page: req.page,
            page_size: req.page_size,
            total_items: total,
            total_pages: total_pages as i32,
        };

        info!("✅ Found {} trashed roles (total: {})", data.len(), total);

        Ok(ApiResponsePagination {
            status: "success".to_string(),
            message: "Trashed roles retrieved successfully".to_string(),
            data,
            pagination,
        })
    }

    async fn find_by_id(&self, id: i32) -> Result<ApiResponse<RoleResponse>, ServiceError> {
        info!("🆔 Finding role by ID: {}", id);

        let role = self
            .query
            .find_by_id(id)
            .await
            .map_err(|e| {
                error!("❌ Database error while finding role ID {}: {:?}", id, e);
                ServiceError::Repo(e)
            })?
            .ok_or_else(|| {
                error!("❌ Role not found with ID: {}", id);
                ServiceError::Custom("Role not found".to_string())
            })?;

        let response = RoleResponse::from(role);

        info!("✅ Found role: '{}' (ID: {})", response.name, id);

        Ok(ApiResponse {
            status: "success".to_string(),
            message: "Role retrieved successfully".to_string(),
            data: response,
        })
    }

    async fn find_by_user_id(
        &self,
        user_id: i32,
    ) -> Result<ApiResponse<Vec<RoleResponse>>, ServiceError> {
        info!("👥 Finding roles for user ID: {}", user_id);

        let roles = self.query.find_by_user_id(user_id).await.map_err(|e| {
            error!("❌ Failed to fetch roles for user ID {}: {:?}", user_id, e);
            ServiceError::Repo(e)
        })?;

        let response: Vec<RoleResponse> = roles.into_iter().map(RoleResponse::from).collect();

        info!("✅ Found {} roles for user ID: {}", response.len(), user_id);

        Ok(ApiResponse {
            status: "success".to_string(),
            message: "User roles retrieved successfully".to_string(),
            data: response,
        })
    }
}
