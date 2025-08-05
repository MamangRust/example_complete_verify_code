use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;

#[derive(Debug, Serialize, Deserialize, ToSchema, FromRow)]
pub struct ResetTokenModel {
    pub reset_token_id: i32,
    pub token: String,
    pub user_id: i32,
    pub expired_date: NaiveDateTime,
}
