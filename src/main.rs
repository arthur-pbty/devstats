use devstats::{app, AppState};
use std::{env, net::SocketAddr};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let bind = env::var("BIND_ADDR").unwrap_or_else(|_| "0.0.0.0:8080".into());
    let addr: SocketAddr = bind.parse()?;
    let listener = tokio::net::TcpListener::bind(addr).await?;
    println!("devstats prêt sur http://{addr}");
    axum::serve(listener, app(AppState::test())).with_graceful_shutdown(arret()).await?;
    Ok(())
}

/// Ctrl+C ou SIGTERM (envoyé par `docker stop`).
async fn arret() {
    let mut term = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()).expect("signal SIGTERM");
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {}
        _ = term.recv() => {}
    }
}
