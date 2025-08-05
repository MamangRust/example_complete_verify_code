use crate::model::UserRoleModel;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct UserRoleResponse {
    pub user_role_id: i32,
    #[serde(rename = "user_id")]
    pub user_id: i32,
    #[serde(rename = "role_id")]
    pub role_id: i32,
    #[serde(rename = "created_at")]
    pub created_at: Option<String>,
    #[serde(rename = "updated_at")]
    pub updated_at: Option<String>,
    #[serde(rename = "deleted_at")]
    pub deleted_at: Option<String>,
}

impl From<UserRoleModel> for UserRoleResponse {
    fn from(value: UserRoleModel) -> Self {
        Self {
            user_role_id: value.user_role_id,
            user_id: value.user_id,
            role_id: value.role_id,
            created_at: value.created_at.map(|dt| dt.to_string()),
            updated_at: value.updated_at.map(|dt| dt.to_string()),
            deleted_at: value.deleted_at.map(|dt| dt.to_string()),
        }
    }
}
