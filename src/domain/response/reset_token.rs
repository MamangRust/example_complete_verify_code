use crate::model::ResetTokenModel;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct ResetTokenResponse {
    pub id: i32,
    pub token: String,
    #[serde(rename = "user_id")]
    pub user_id: i32,
    #[serde(rename = "expired_at")]
    pub expired_at: String,
}

impl From<ResetTokenModel> for ResetTokenResponse {
    fn from(value: ResetTokenModel) -> Self {
        ResetTokenResponse {
            id: value.reset_token_id,
            token: value.token,
            user_id: value.user_id,
            expired_at: value.expired_date.to_string(),
        }
    }
}
