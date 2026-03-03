use axum::{Extension, Router};
use backend_server::settings::Settings;
use backend_server::{AppState, features, socket};
use socketioxide::SocketIo;
use std::sync::Arc;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Setup logging
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| {
                if cfg!(debug_assertions) {
                    "debug".into()
                } else {
                    "info".into()
                }
            }),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Load configuration
    let settings = Settings::new().unwrap();
    let settings = Arc::new(settings);

    let app_state = AppState {
        config: settings.clone(),
    };

    let (socket_layer, io) = SocketIo::builder().build_layer();
    socket::register_ws(io.clone());

    let app = Router::new()
        .merge(features::system::health_route())
        .nest("/api", features::meeting::routes())
        .layer(socket_layer) // Add Socket.IO layer
        .layer(Extension(io.clone()))
        .layer(TraceLayer::new_for_http())
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any),
        )
        .with_state(app_state);

    // Start server
    let addr = format!("{}:{}", settings.server.host, settings.server.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!("Listening on {}", addr);

    axum::serve(listener, app)
        .with_graceful_shutdown(socket::shutdown_signal(io))
        .await?;

    Ok(())
}
