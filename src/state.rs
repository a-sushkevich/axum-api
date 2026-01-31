use std::sync::Arc;

use crate::config::Config;
use crate::services::UserService;

/// Application state shared across handlers via `State<AppState>`.
#[derive(Clone)]
pub struct AppState {
    /// Available to handlers for app config (e.g. feature flags, limits).
    #[allow(dead_code)]
    pub config: Arc<Config>,
    pub user_service: Arc<UserService>,
}

impl AppState {
    pub fn new(config: Config, user_service: UserService) -> Self {
        Self {
            config: Arc::new(config),
            user_service: Arc::new(user_service),
        }
    }
}
