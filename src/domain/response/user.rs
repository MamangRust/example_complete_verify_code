use crate::model::UserModel;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct UserResponse {
    pub id: i32,
    #[serde(rename = "firstname")]
    pub first_name: String,
    #[serde(rename = "lastname")]
    pub last_name: String,
    pub email: String,
    #[serde(rename = "created_at")]
    pub created_at: Option<String>,
    #[serde(rename = "updated_at")]
    pub updated_at: Option<String>,
}

impl From<UserModel> for UserResponse {
    fn from(value: UserModel) -> Self {
        Self {
            id: value.user_id,
            first_name: value.firstname,
            last_name: value.lastname,
            email: value.email,
            created_at: value.created_at.map(|dt| dt.to_string()),
            updated_at: value.updated_at.map(|dt| dt.to_string()),
        }
    }
}

pub fn to_user_response(opt: Option<UserModel>) -> Option<UserResponse> {
    opt.map(UserResponse::from)
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct UserResponseDeleteAt {
    pub id: i32,
    #[serde(rename = "firstname")]
    pub first_name: String,
    #[serde(rename = "lastname")]
    pub last_name: String,
    pub email: String,
    #[serde(rename = "created_at")]
    pub created_at: Option<String>,
    #[serde(rename = "updated_at")]
    pub updated_at: Option<String>,
    #[serde(rename = "deleted_at")]
    pub deleted_at: Option<String>,
}

impl From<UserModel> for UserResponseDeleteAt {
    fn from(value: UserModel) -> Self {
        Self {
            id: value.user_id,
            first_name: value.firstname,
            last_name: value.lastname,
            email: value.email,
            created_at: value.created_at.map(|dt| dt.to_string()),
            updated_at: value.updated_at.map(|dt| dt.to_string()),
            deleted_at: value.deleted_at.map(|dt| dt.to_string()),
        }
    }
}

pub fn to_user_response_deleted(opt: Option<UserModel>) -> Option<UserResponseDeleteAt> {
    opt.map(UserResponseDeleteAt::from)
}
