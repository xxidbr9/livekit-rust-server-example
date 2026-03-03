use axum::{Json, extract::State};

use crate::{
    AppState,
    error::AppError,
    features::meeting::{dto, service},
};

pub async fn create_room(
    State(state): State<AppState>,
    Json(payload): Json<dto::GoBackendRequest>,
) -> Result<Json<dto::GoBackendCreateRoomResponse>, AppError> {
    if payload.identity.is_empty() {
        return Err(AppError::ValidationError(
            "identity is required".to_string(),
        ));
    }

    if payload.room_name.is_empty() {
        return Err(AppError::ValidationError(
            "room_name is required".to_string(),
        ));
    }

    let token = service::generate_token(
        &state.config.livekit,
        &payload.identity,
        &payload.identity,
        &payload.room_name,
        &String::new(),
    )?;

    Ok(Json(dto::GoBackendCreateRoomResponse {
        message: "success".to_string(),
        data: dto::GoBackendData {
            identity: payload.identity,
            room: dto::GoBackendDataRoom {
                room_name: payload.room_name,
            },
            token,
        },
    }))
}
