use crate::config::ServerConfig;
use crate::error::ServerResult;
use std::sync::Arc;

#[derive(Clone)]
pub struct ServerState {
    pub config: Arc<ServerConfig>,
}

impl ServerState {
    pub async fn initialize() -> ServerResult<Self> {
        let config = ServerConfig::load_from_env()?;

        let state = Self {
            config: Arc::new(config),
        };

        Ok(state)
    }
}
