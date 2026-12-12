//! Langue de la requête : française à la racine, anglaise sous /en/.
//!
//! Le middleware retire le préfixe /en avant le routage et fixe la langue pour toute la requête :
//! les gabarits appellent `t("français", "english")` et `lien("/chemin")` sans recevoir la langue en paramètre.
//! Hors requête (tests, collecte en arrière-plan), la langue est le français.

use axum::{
    extract::Request,
    http::{header, HeaderValue, StatusCode, Uri},
    middleware::Next,
    response::{IntoResponse, Response},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Langue {
    Fr,
    En,
}

tokio::task_local! {
    static LANGUE: Langue;
}

/// Langue de la requête en cours (français hors requête).
pub fn courante() -> Langue {
    LANGUE.try_with(|l| *l).unwrap_or(Langue::Fr)
}

pub fn en() -> bool {
    courante() == Langue::En
}

/// Le texte dans la langue de la requête.
pub fn t<'a>(fr: &'a str, en: &'a str) -> &'a str {
    match courante() {
        Langue::Fr => fr,
        Langue::En => en,
    }
}

/// Préfixe des adresses du site : "" ou "/en".
pub fn p() -> &'static str {
    t("", "/en")
}

/// Adresse interne dans la langue de la requête : `lien("/a-propos")` → `/en/a-propos`.
pub fn lien(chemin: &str) -> String {
    match (courante(), chemin) {
        (Langue::Fr, _) => chemin.to_string(),
        (Langue::En, "/") => "/en/".to_string(),
        (Langue::En, c) => format!("/en{c}"),
    }
}

/// Adresse d'un de mes autres sites (« https://x.arthurp.fr ») dans la langue de la requête.
pub fn site(url: &str) -> String {
    match courante() {
        Langue::Fr => url.to_string(),
        Langue::En => format!("{}/en/", url.trim_end_matches('/')),
    }
}

/// Exécute `f` dans la langue `l` (tests, rendus hors requête).
pub async fn avec<F: std::future::Future>(l: Langue, f: F) -> F::Output {
    LANGUE.scope(l, f).await
}

/// Le chemin d'une page dans l'autre langue (pour hreflang et le bouton FR/EN), à partir du chemin français.
/// Les pages légales ont un nom anglais : /mentions-legales ↔ /en/legal-notice, /confidentialite ↔ /en/privacy.
pub fn alterne(chemin_fr: &str) -> (String, String) {
    let en = match chemin_fr {
        "/" => "/en/".to_string(),
        "/mentions-legales" => "/en/legal-notice".to_string(),
        "/confidentialite" => "/en/privacy".to_string(),
        c => format!("/en{c}"),
    };
    (chemin_fr.to_string(), en)
}

/// Middleware à placer devant le routeur : /en → /en/, /en/x → x en anglais, en-tête Content-Language.
pub async fn middleware(mut req: Request, next: Next) -> Response {
    let chemin = req.uri().path().to_string();
    if chemin == "/en" {
        let cible = match req.uri().query() {
            Some(q) => format!("/en/?{q}"),
            None => "/en/".to_string(),
        };
        return (StatusCode::PERMANENT_REDIRECT, [(header::LOCATION, cible)]).into_response();
    }
    let langue = match chemin.strip_prefix("/en/") {
        Some(reste) => {
            let mut pq = format!("/{reste}");
            if let Some(q) = req.uri().query() {
                pq.push('?');
                pq.push_str(q);
            }
            if let Ok(u) = pq.parse::<Uri>() {
                *req.uri_mut() = u;
            }
            Langue::En
        }
        None => Langue::Fr,
    };
    let mut r = LANGUE.scope(langue, next.run(req)).await;
    let est_html = r.headers().get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()).is_some_and(|v| v.starts_with("text/html"));
    if est_html {
        r.headers_mut().insert(header::CONTENT_LANGUAGE, HeaderValue::from_static(if langue == Langue::En { "en" } else { "fr" }));
    }
    // Les redirections internes (/u/x → /u/y) gardent la langue.
    if langue == Langue::En && r.status().is_redirection() {
        if let Some(loc) = r.headers().get(header::LOCATION).and_then(|v| v.to_str().ok()).map(str::to_string) {
            if loc.starts_with('/') && !loc.starts_with("/en/") && !loc.starts_with("//") {
                let nouveau = if loc == "/" { "/en/".to_string() } else { format!("/en{loc}") };
                if let Ok(v) = HeaderValue::from_str(&nouveau) {
                    r.headers_mut().insert(header::LOCATION, v);
                }
            }
        }
    }
    r
}
