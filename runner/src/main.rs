use tokio::process::Command;
use tokio::select;
use tokio::signal;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mut livekit = Command::new("livekit-server.exe")
        .arg("--config")
        .arg("keys.yaml")
        .spawn()?;

    let mut backend = Command::new("backend-server.exe")
        .env("RUST_LOG", "info,backend_server=debug")
        .spawn()?;

    select! {
        _ = signal::ctrl_c() => {},
        _ = livekit.wait() => {},
        _ = backend.wait() => {},
    }

    let _ = livekit.kill().await;
    let _ = backend.kill().await;

    Ok(())
}
