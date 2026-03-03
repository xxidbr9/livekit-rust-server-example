use serde::Serialize;

#[derive(Serialize)]
pub struct GoBackendHealthResponse {
    pub status: String,
}
