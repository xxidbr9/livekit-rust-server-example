use crate::{AppState, features::meeting::handler};
use axum::{Router, routing::post};

pub fn routes() -> Router<AppState> {
    Router::new().route("/rooms", post(handler::create_room))
}
