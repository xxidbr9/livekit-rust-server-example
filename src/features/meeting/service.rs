use livekit_api::access_token::{AccessToken, VideoGrants};

use crate::{error::AppError, settings::LiveKitConfig};

pub fn generate_token(
    config: &LiveKitConfig,
    identity: &str,
    name: &str,
    room: &str,
    metadata: &str,
) -> Result<String, AppError> {
    let mut grants = VideoGrants::default();
    grants.room_join = true;
    grants.room = room.to_string();
    grants.can_publish = true;
    grants.can_subscribe = true;
    grants.can_update_own_metadata = true;

    let token = AccessToken::with_api_key(&config.api_key, &config.api_secret)
        .with_identity(identity)
        .with_name(name)
        .with_metadata(metadata)
        .with_grants(grants)
        .to_jwt()
        .map_err(|e| anyhow::anyhow!("LiveKit token error: {}", e))?;

    Ok(token)
}
