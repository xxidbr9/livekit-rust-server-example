use axum::{Json, extract::State};

use crate::{
    AppState,
    error::AppError,
    features::system::{dto, service},
};

pub async fn health_check(
    State(state): State<AppState>,
) -> Result<Json<dto::GoBackendHealthResponse>, AppError> {
    let livekit_health = service::check_livekit_health(&state.config.livekit).await;

    if !livekit_health {
        return Err(AppError::InternalError(anyhow::anyhow!(
            "LiveKit health check failed"
        )));
    }

    Ok(Json(dto::GoBackendHealthResponse {
        status: "ok".to_string(),
    }))
}
