mod command;
mod query;

use self::command::UserCommandService;
use self::query::UserQueryService;
use crate::abstract_trait::{
    DynUserCommandRepository, DynUserCommandService, DynUserQueryRepository, DynUserQueryService,
};
use std::{fmt, sync::Arc};

#[derive(Clone)]
pub struct UserService {
    pub query: DynUserQueryService,
    pub command: DynUserCommandService,
}

impl fmt::Debug for UserService {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UserService")
            .field("query", &"Arc<dyn UserQueryServiceTrait>")
            .field("command", &"Arc<dyn UserCommandServiceTrait>")
            .finish()
    }
}

impl UserService {
    pub fn new(query: DynUserQueryRepository, command: DynUserCommandRepository) -> Self {
        let query_service = Arc::new(UserQueryService::new(query)) as DynUserQueryService;

        let command_service = Arc::new(UserCommandService::new(command)) as DynUserCommandService;

        Self {
            query: query_service,
            command: command_service,
        }
    }
}
