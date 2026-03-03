use std::sync::Arc;

pub mod error;
pub mod features;
pub mod settings;
pub mod socket;

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<settings::Settings>,
}
