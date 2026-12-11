//! Accès à l'API GitHub : jeton, User-Agent, limiteur partagé et erreurs typées.

use anyhow::{Context, Result};
use async_trait::async_trait;
use serde_json::Value;
use std::time::Duration;
use tokio::sync::Mutex;
use tokio::time::Instant;

pub const USER_AGENT: &str = "devstats (devstats.arthurp.fr)";
pub const API: &str = "https://api.github.com";

/// Erreurs qui changent le comportement de la collecte.
#[derive(Debug, Clone, PartialEq)]
pub enum ErreurGh {
    /// Jeton absent, révoqué ou refusé (401).
    Jeton,
    /// Quota épuisé ou presque : reprendre à cette date.
    Quota { reprise: chrono::DateTime<chrono::Utc> },
    /// Réseau, 5xx, réponse illisible.
    Reseau(String),
}

impl std::fmt::Display for ErreurGh {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ErreurGh::Jeton => write!(f, "jeton GitHub refusé"),
            ErreurGh::Quota { reprise } => write!(f, "quota GitHub atteint, reprise à {reprise}"),
            ErreurGh::Reseau(e) => write!(f, "GitHub injoignable : {e}"),
        }
    }
}
impl std::error::Error for ErreurGh {}

#[async_trait]
pub trait Fetch: Send + Sync {
    /// Réponse GraphQL complète (`data`, `errors`).
    async fn graphql(&self, query: &str, vars: Value) -> Result<Value>;
    /// GET REST sur un chemin (`/repos/…`) ; `Ok(None)` pour un 404.
    async fn rest(&self, chemin: &str) -> Result<Option<Value>>;
    /// Image d'avatar (`avatars.githubusercontent.com` seulement), sans jeton ; `None` si indisponible.
    async fn avatar(&self, _url: &str) -> Option<Vec<u8>> {
        None
    }
}

pub const AVATARS: &str = "https://avatars.githubusercontent.com/";
const AVATAR_MAX: usize = 2_000_000;

/// Garantit un intervalle minimal entre deux passages, pour tous les appelants.
pub struct Limiteur {
    intervalle: Duration,
    prochain: Mutex<Option<Instant>>,
}

impl Limiteur {
    pub fn new(intervalle: Duration) -> Self {
        Limiteur { intervalle, prochain: Mutex::new(None) }
    }

    pub async fn attendre(&self) {
        let mut p = self.prochain.lock().await;
        let maintenant = Instant::now();
        let depart = match *p {
            Some(t) if t > maintenant => t,
            _ => maintenant,
        };
        *p = Some(depart + self.intervalle);
        drop(p);
        tokio::time::sleep_until(depart).await;
    }
}

pub struct ReqwestGh {
    client: reqwest::Client,
    /// Client sans jeton, pour les avatars.
    images: reqwest::Client,
    jeton: String,
    limiteur: Limiteur,
}

impl ReqwestGh {
    pub fn new(jeton: String, limiteur: Limiteur) -> Result<Self> {
        let client = reqwest::Client::builder().user_agent(USER_AGENT).timeout(Duration::from_secs(30)).build().context("client HTTP")?;
        let images = reqwest::Client::builder().user_agent(USER_AGENT).timeout(Duration::from_secs(10)).redirect(reqwest::redirect::Policy::none()).build().context("client HTTP")?;
        Ok(ReqwestGh { client, images, jeton, limiteur })
    }

    async fn envoyer(&self, req: reqwest::RequestBuilder) -> Result<Option<Value>> {
        self.limiteur.attendre().await;
        let r = req
            .bearer_auth(&self.jeton)
            .header("accept", "application/vnd.github+json")
            .header("x-github-api-version", "2022-11-28")
            .send()
            .await
            .map_err(|e| ErreurGh::Reseau(e.without_url().to_string()))?;
        let s = r.status().as_u16();
        let reste = r.headers().get("x-ratelimit-remaining").and_then(|v| v.to_str().ok()).and_then(|v| v.parse::<u32>().ok());
        let reset = r.headers().get("x-ratelimit-reset").and_then(|v| v.to_str().ok()).and_then(|v| v.parse::<i64>().ok());
        match s {
            401 => return Err(ErreurGh::Jeton.into()),
            404 => return Ok(None),
            403 | 429 if reste == Some(0) || s == 429 => {
                let reprise = reset.and_then(|t| chrono::DateTime::from_timestamp(t, 0)).unwrap_or_else(|| chrono::Utc::now() + chrono::Duration::hours(1));
                return Err(ErreurGh::Quota { reprise }.into());
            }
            200..=299 => {}
            _ => return Err(ErreurGh::Reseau(format!("HTTP {s}")).into()),
        }
        let v: Value = r.json().await.map_err(|e| ErreurGh::Reseau(format!("réponse illisible : {}", e.without_url())))?;
        Ok(Some(v))
    }
}

#[async_trait]
impl Fetch for ReqwestGh {
    async fn graphql(&self, query: &str, vars: Value) -> Result<Value> {
        let corps = serde_json::json!({ "query": query, "variables": vars });
        self.envoyer(self.client.post(format!("{API}/graphql")).json(&corps)).await?.ok_or_else(|| ErreurGh::Reseau("GraphQL : 404".into()).into())
    }

    async fn rest(&self, chemin: &str) -> Result<Option<Value>> {
        self.envoyer(self.client.get(format!("{API}{chemin}"))).await
    }

    async fn avatar(&self, url: &str) -> Option<Vec<u8>> {
        if !url.starts_with(AVATARS) {
            return None;
        }
        let r = self.images.get(url).send().await.ok()?;
        if !r.status().is_success() || r.content_length().is_some_and(|n| n as usize > AVATAR_MAX) {
            return None;
        }
        let o = r.bytes().await.ok()?;
        (o.len() <= AVATAR_MAX).then(|| o.to_vec())
    }
}
