use crate::state::ServerState;
use axum::Router;

mod layers;
mod routes;

pub fn build(state: &ServerState) -> Router<ServerState> {
    Router::new().merge(routes::build_routes(state))
}
