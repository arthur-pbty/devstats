//! Limite le nombre de nouvelles collectes par adresse IP (10 par heure).

use axum::http::HeaderMap;
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub const MAX_PAR_HEURE: usize = 10;

#[derive(Default)]
pub struct LimiteIp(Mutex<HashMap<String, Vec<Instant>>>);

/// IP du visiteur : premier élément de `X-Forwarded-For` (posé par Caddy), sinon l'adresse du socket.
pub fn ip(h: &HeaderMap, socket: Option<SocketAddr>) -> String {
    h.get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(',').next())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .or_else(|| socket.map(|s| s.ip().to_string()))
        .unwrap_or_else(|| "inconnue".into())
}

impl LimiteIp {
    /// Enregistre une nouvelle collecte si la limite le permet.
    pub fn autoriser(&self, ip: &str) -> bool {
        let mut m = self.0.lock().unwrap();
        let heure = Duration::from_secs(3600);
        m.retain(|_, v| {
            v.retain(|t| t.elapsed() < heure);
            !v.is_empty()
        });
        let v = m.entry(ip.to_string()).or_default();
        if v.len() >= MAX_PAR_HEURE {
            return false;
        }
        v.push(Instant::now());
        true
    }
}
