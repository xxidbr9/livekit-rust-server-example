use socketioxide::{SocketIo, extract::SocketRef};
// use std::time::Duration;
// use tokio::signal;

#[cfg(windows)]
use tokio::signal::windows::{ctrl_c, ctrl_close, ctrl_logoff, ctrl_shutdown};
use tracing::info;

pub async fn shutdown_signal(io: SocketIo) {
    #[cfg(windows)]
    {
        let mut sig_int = ctrl_c().expect("failed to install ctrl_c handler");
        let mut sig_close = ctrl_close().expect("failed to install ctrl_close handler");
        let mut sig_shutdown = ctrl_shutdown().expect("failed to install ctrl_shutdown handler");
        let mut sig_logoff = ctrl_logoff().expect("failed to install ctrl_logoff handler");

        tokio::select! {
            _ = sig_int.recv() => {},
            _ = sig_close.recv() => {},
            _ = sig_shutdown.recv() => {},
            _ = sig_logoff.recv() => {},
        }
    }

    #[cfg(not(windows))]
    {
        let _ = signal::ctrl_c().await;
    }

    io.emit(
        "system:force_close",
        &serde_json::json!({
            "reason": "server_shutdown"
        }),
    )
    .await
    .ok();

    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
}

pub fn register_ws(io: SocketIo) {
    io.ns("/", async |socket: SocketRef| {
        register_socket(socket.clone()).await;
    });
}

pub async fn register_socket(socket: SocketRef) {
    info!("Socket connected: {}", socket.id);

    // Handle disconnect
    socket.on("disconnect", |socket: SocketRef| async move {
        info!("Socket disconnected: {}", socket.id);
    });
}
