use crate::api::layers::rate_limit::build_rate_limit_layer;
use crate::state::ServerState;
use axum::Router;

pub fn build_routes(state: &ServerState) -> Router<ServerState> {
    Router::new().layer(build_rate_limit_layer())
}
