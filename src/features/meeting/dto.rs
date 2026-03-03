use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
pub struct GoBackendRequest {
    pub room_name: String,
    pub identity: String,
}

#[derive(Serialize)]
pub struct GoBackendDataRoom {
    pub room_name: String,
}

#[derive(Serialize)]
pub struct GoBackendData {
    pub room: GoBackendDataRoom,
    pub identity: String,
    pub token: String,
}

#[derive(Serialize)]
pub struct GoBackendCreateRoomResponse {
    pub message: String,
    pub data: GoBackendData,
}
