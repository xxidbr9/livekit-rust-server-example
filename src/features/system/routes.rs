use crate::{AppState, features::system::handler};
use axum::{Router, routing::get};

pub fn health_route() -> Router<AppState> {
    Router::new().route("/health", get(handler::health_check))
}
