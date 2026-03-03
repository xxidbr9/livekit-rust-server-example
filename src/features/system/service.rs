use reqwest::Client;
use std::time::Duration;

use crate::settings::LiveKitConfig;

pub async fn check_livekit_health(livkit_config: &LiveKitConfig) -> bool {
    let url = livkit_config.url.clone();
    Client::new()
        .get(url)
        .timeout(Duration::from_secs(2))
        .send()
        .await
        .map(|r| r.status().is_success())
        .unwrap_or(false)
}
