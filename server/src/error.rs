pub type ServerResult<T> = Result<T, ServerError>;

#[derive(Debug, thiserror::Error)]
pub enum ServerError {
    #[error("Environment variable error: {0}")]
    Env(#[from] std::env::VarError),
}
