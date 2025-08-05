use crate::{
    abstract_trait::{DynUserQueryRepository, UserQueryServiceTrait},
    domain::{
        request::FindAllUsers,
        response::{
            ApiResponse, ApiResponsePagination, Pagination, UserResponse, UserResponseDeleteAt,
        },
    },
    errors::ServiceError,
};
use async_trait::async_trait;

use tracing::{error, info};

pub struct UserQueryService {
    pub query: DynUserQueryRepository,
}

impl UserQueryService {
    pub fn new(query: DynUserQueryRepository) -> Self {
        Self { query }
    }
}

#[async_trait]
impl UserQueryServiceTrait for UserQueryService {
    async fn find_all(
        &self,
        req: &FindAllUsers,
    ) -> Result<ApiResponsePagination<Vec<UserResponse>>, ServiceError> {
        info!(
            "🔍 Finding all users | Page: {}, Size: {}, Search: '{}'",
            req.page, req.page_size, req.search
        );

        let (users, total) = self.query.find_all(req).await.map_err(|e| {
            error!("❌ Failed to fetch all users: {:?}", e);
            ServiceError::Repo(e)
        })?;

        let response: Vec<UserResponse> = users.into_iter().map(UserResponse::from).collect();

        let total_pages = ((total - 1) / req.page_size as i64) + 1;

        let pagination = Pagination {
            page: req.page,
            page_size: req.page_size,
            total_items: total,
            total_pages: total_pages as i32,
        };

        info!("✅ Found {} users (total: {})", response.len(), total);

        Ok(ApiResponsePagination {
            status: "success".to_string(),
            message: "Users retrieved successfully".to_string(),
            data: response,
            pagination,
        })
    }

    async fn find_active(
        &self,
        req: &FindAllUsers,
    ) -> Result<ApiResponsePagination<Vec<UserResponse>>, ServiceError> {
        info!(
            "🟢 Finding active users | Page: {}, Size: {}, Search: '{}'",
            req.page, req.page_size, req.search
        );

        let (users, total) = self.query.find_active(req).await.map_err(|e| {
            error!("❌ Failed to fetch active users: {:?}", e);
            ServiceError::Repo(e)
        })?;

        let response: Vec<UserResponse> = users.into_iter().map(UserResponse::from).collect();

        let total_pages = ((total - 1) / req.page_size as i64) + 1;

        let pagination = Pagination {
            page: req.page,
            page_size: req.page_size,
            total_items: total,
            total_pages: total_pages as i32,
        };

        info!(
            "✅ Found {} active users (total: {})",
            response.len(),
            total
        );

        Ok(ApiResponsePagination {
            status: "success".to_string(),
            message: "Active users retrieved successfully".to_string(),
            data: response,
            pagination,
        })
    }

    async fn find_trashed(
        &self,
        req: &FindAllUsers,
    ) -> Result<ApiResponsePagination<Vec<UserResponseDeleteAt>>, ServiceError> {
        info!(
            "🗑️ Finding trashed users | Page: {}, Size: {}, Search: '{}'",
            req.page, req.page_size, req.search
        );

        let (users, total) = self.query.find_trashed(req).await.map_err(|e| {
            error!("❌ Failed to fetch trashed users: {:?}", e);
            ServiceError::Repo(e)
        })?;

        let response: Vec<UserResponseDeleteAt> =
            users.into_iter().map(UserResponseDeleteAt::from).collect();

        let total_pages = ((total - 1) / req.page_size as i64) + 1;

        let pagination = Pagination {
            page: req.page,
            page_size: req.page_size,
            total_items: total,
            total_pages: total_pages as i32,
        };

        info!(
            "✅ Found {} trashed users (total: {})",
            response.len(),
            total
        );

        Ok(ApiResponsePagination {
            status: "success".to_string(),
            message: "Trashed users retrieved successfully".to_string(),
            data: response,
            pagination,
        })
    }

    async fn find_by_id(&self, id: i32) -> Result<ApiResponse<UserResponse>, ServiceError> {
        info!("🆔 Finding user by ID: {}", id);

        let user = self
            .query
            .find_by_id(id)
            .await
            .map_err(|e| {
                error!("❌ Database error while finding user ID {}: {:?}", id, e);
                ServiceError::Repo(e)
            })?
            .ok_or_else(|| {
                error!("❌ User not found with ID: {}", id);
                ServiceError::Custom("User not found".to_string())
            })?;

        let response = UserResponse::from(user);

        info!("✅ Found user: '{}' (ID: {})", response.email, id);

        Ok(ApiResponse {
            status: "success".to_string(),
            message: "User retrieved successfully".to_string(),
            data: response,
        })
    }
}
