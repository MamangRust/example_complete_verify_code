use crate::{
    abstract_trait::{
        DynEmailService, DynHashing, DynRoleQueryRepository, DynUserCommandRepository,
        DynUserQueryRepository, DynUserRoleCommandRepository, RegisterServiceTrait,
    },
    domain::{
        request::{CreateUserRequest, CreateUserRoleRequest, EmailRequest, RegisterRequest},
        response::{ApiResponse, UserResponse},
    },
    errors::ServiceError,
    utils::{EmailTemplate, generate_random_string},
};
use async_trait::async_trait;
use tracing::{error, info};

pub struct RegisterService {
    pub query: DynUserQueryRepository,
    pub command: DynUserCommandRepository,
    pub role: DynRoleQueryRepository,
    pub user_role: DynUserRoleCommandRepository,
    pub email_service: DynEmailService,
    pub hash: DynHashing,
}

impl RegisterService {
    pub fn new(
        query: DynUserQueryRepository,
        command: DynUserCommandRepository,
        role: DynRoleQueryRepository,
        user_role: DynUserRoleCommandRepository,
        email_service: DynEmailService,
        hash: DynHashing,
    ) -> Self {
        Self {
            query,
            command,
            role,
            user_role,
            email_service,
            hash,
        }
    }
}

#[async_trait]
impl RegisterServiceTrait for RegisterService {
    async fn register(
        &self,
        req: &RegisterRequest,
    ) -> Result<ApiResponse<UserResponse>, ServiceError> {
        info!("🔐 Starting registration for email: {}", req.email);

        let existing_user = self
            .query
            .find_by_email(&req.email)
            .await
            .map_err(ServiceError::Repo)?;

        if existing_user.is_some() {
            error!("❌ Email already exists: {}", req.email);
            return Err(ServiceError::Custom("Email already registered".to_string()));
        }

        let hashed_password = self.hash.hash_password(&req.password).await.map_err(|e| {
            error!("❌ Failed to hash password: {:?}", e);
            ServiceError::Internal("Failed to hash password".into())
        })?;

        const DEFAULT_ROLE_NAME: &str = "ROLE_ADMIN";
        let role = self
            .role
            .find_by_name(DEFAULT_ROLE_NAME)
            .await
            .map_err(ServiceError::Repo)?
            .ok_or_else(|| {
                error!("❌ Role not found: {}", DEFAULT_ROLE_NAME);
                ServiceError::Custom("Default role not found".to_string())
            })?;

        let verified_code = generate_random_string(10).map_err(|e| {
            error!("❌ Failed to generate verification code: {:?}", e);
            ServiceError::Internal("Failed to generate verification code".into())
        })?;

        let new_request = &CreateUserRequest {
            firstname: req.firstname.clone(),
            lastname: req.lastname.clone(),
            password: hashed_password,
            email: req.email.clone(),
            confirm_password: req.confirm_password.clone(),
            verification_code: verified_code.clone(),
            is_verified: false,
        };

        let new_user = self.command.create_user(new_request).await.map_err(|e| {
            error!("❌ Failed to create user: {:?}", e);
            ServiceError::Repo(e)
        })?;

        let assign_role_request = CreateUserRoleRequest {
            user_id: new_user.user_id,
            role_id: role.role_id,
        };

        self.user_role
            .assign_role_to_user(&assign_role_request)
            .await
            .map_err(|e| {
                error!(
                    "❌ Failed to assign role {} to user {}: {:?}",
                    role.role_id, new_user.user_id, e
                );
                ServiceError::Repo(e)
            })?;

        let template = EmailTemplate {
            title: "Welcome to SanEdge",
            message: "Your account has been successfully created.",
            button: "Login Now",
            link: format!("https://sanedge.example.com/login?verify_code={verified_code}"),
        };

        let email_request = EmailRequest {
            to: new_user.email.clone(),
            subject: "Welcome to SanEdge".into(),
            data: template,
        };

        if let Err(e) = self.email_service.send(&email_request).await {
            error!(
                "❌ Failed to send verification email to {}: {:?}",
                new_user.email, e
            );
        }

        let user_response = UserResponse {
            id: new_user.user_id,
            first_name: new_user.firstname,
            last_name: new_user.lastname,
            email: new_user.email,
            created_at: new_user
                .created_at
                .map(|dt| dt.format("%Y-%m-%d %H:%M:%S").to_string()),
            updated_at: new_user
                .updated_at
                .map(|dt| dt.format("%Y-%m-%d %H:%M:%S").to_string()),
        };

        info!(
            "✅ User registered successfully: {} {} ({})",
            user_response.first_name, user_response.last_name, user_response.email
        );

        Ok(ApiResponse {
            status: "success".to_string(),
            message: "User registered successfully".to_string(),
            data: user_response,
        })
    }
}
