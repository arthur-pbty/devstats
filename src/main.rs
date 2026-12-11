use devstats::db::Db;
use devstats::http::{Limiteur, ReqwestGh};
use devstats::{app, AppState};
use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;
use std::{env, net::SocketAddr, path::PathBuf};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let bind = env::var("BIND_ADDR").unwrap_or_else(|_| "0.0.0.0:8080".into());
    let dir = PathBuf::from(env::var("DATA_DIR").unwrap_or_else(|_| "/data".into()));
    std::fs::create_dir_all(&dir)?;
    let db = Db::ouvrir(&dir.join("devstats.db"))?;
    let exclus: HashSet<String> = std::fs::read_to_string(dir.join("exclus.txt")).unwrap_or_default().lines().filter_map(devstats::recherche::login).collect();
    let jeton = env::var("GITHUB_TOKEN").unwrap_or_default();
    if jeton.trim().is_empty() {
        eprintln!("GITHUB_TOKEN absent : les collectes échoueront (jeton refusé).");
    }
    let gh = Arc::new(ReqwestGh::new(jeton.trim().to_string(), Limiteur::new(Duration::from_millis(500)))?);
    let collecte = env::var("COLLECTE").as_deref() != Ok("0");
    let state = AppState::avec(db, gh, exclus, dir, collecte);
    let addr: SocketAddr = bind.parse()?;
    let listener = tokio::net::TcpListener::bind(addr).await?;
    println!("devstats prêt sur http://{addr} (collecte {})", if collecte { "active" } else { "désactivée" });
    axum::serve(listener, app(state)).with_graceful_shutdown(arret()).await?;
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
