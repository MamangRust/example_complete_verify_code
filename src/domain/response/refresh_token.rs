use crate::model::RefreshTokenModel;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct RefreshTokenResponse {
    #[serde(rename = "user_id")]
    pub user_id: i32,
    pub token: String,
    #[serde(rename = "expired_at")]
    pub expired_at: String,
    #[serde(rename = "created_at")]
    pub created_at: Option<String>,
    #[serde(rename = "updated_at")]
    pub updated_at: Option<String>,
}

impl From<RefreshTokenModel> for RefreshTokenResponse {
    fn from(value: RefreshTokenModel) -> Self {
        RefreshTokenResponse {
            user_id: value.user_id,
            token: value.token,
            expired_at: value.expired_date.to_string(),
            created_at: value.created_at.map(|dt| dt.to_string()),
            updated_at: value.updated_at.map(|dt| dt.to_string()),
        }
    }
}
