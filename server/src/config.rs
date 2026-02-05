use crate::error::ServerResult;

pub struct ServerConfig {
    pub vite_dev_server_url: Option<String>,
}

impl ServerConfig {
    pub fn load_from_env() -> ServerResult<Self> {
        let vite_dev_server_url = std::env::var("VITE_DEV_SERVER_URL").ok();
        Ok(Self {
            vite_dev_server_url,
        })
    }
}
