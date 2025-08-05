mod command;
mod query;

use self::command::RoleCommandService;
use self::query::RoleQueryService;
use crate::abstract_trait::{
    DynRoleCommandRepository, DynRoleCommandService, DynRoleQueryRepository, DynRoleQueryService,
};
use std::{fmt, sync::Arc};

#[derive(Clone)]
pub struct RoleService {
    pub query: DynRoleQueryService,
    pub command: DynRoleCommandService,
}

impl fmt::Debug for RoleService {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RoleService")
            .field("query", &"Arc<dyn RoleQueryServiceTrait>")
            .field("command", &"Arc<dyn RoleCommandServiceTrait>")
            .finish()
    }
}

impl RoleService {
    pub fn new(query: DynRoleQueryRepository, command: DynRoleCommandRepository) -> Self {
        let query_service = Arc::new(RoleQueryService::new(query)) as DynRoleQueryService;
        let command_service = Arc::new(RoleCommandService::new(command)) as DynRoleCommandService;

        Self {
            query: query_service,
            command: command_service,
        }
    }
}
