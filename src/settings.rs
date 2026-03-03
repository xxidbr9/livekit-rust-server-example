use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct LiveKitConfig {
    pub api_key: String,
    pub api_secret: String,
    pub url: String,
}
#[derive(Debug, Clone, Deserialize)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Settings {
    pub server: ServerConfig,
    pub livekit: LiveKitConfig,
}

impl Settings {
    pub fn new() -> anyhow::Result<Self> {
        dotenvy::dotenv().ok();

        let server_host = std::env::var("SERVER_HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
        let server_port = std::env::var("SERVER_PORT")
            .unwrap_or_else(|_| "8080".to_string())
            .parse()?;

        let livekit_api_key =
            std::env::var("LIVEKIT_API_KEY").unwrap_or_else(|_| "devkey".to_string());
        let livekit_api_secret =
            std::env::var("LIVEKIT_API_SECRET").unwrap_or_else(|_| "secret".to_string());
        let livekit_url =
            std::env::var("LIVEKIT_URL").unwrap_or_else(|_| "http://localhost:7880".to_string());

        Ok(Self {
            server: ServerConfig {
                host: server_host,
                port: server_port,
            },
            livekit: LiveKitConfig {
                api_key: livekit_api_key,
                api_secret: livekit_api_secret,
                url: livekit_url,
            },
        })
    }
}
