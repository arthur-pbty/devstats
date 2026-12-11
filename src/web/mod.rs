//! Serveur web : routes, en-têtes de sécurité, état partagé.

pub mod accueil;
pub mod composants;
pub mod graphiques;
pub mod layout;
pub mod limite_ip;
pub mod mes_sites;

use axum::{
    extract::Request,
    http::{header, HeaderValue, StatusCode},
    middleware::{self, Next},
    response::{Html, IntoResponse, Response},
    routing::get,
    Router,
};
use limite_ip::LimiteIp;
use maud::html;
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;

pub const CSP: &str = "default-src 'self'; img-src 'self' https://avatars.githubusercontent.com data: blob:; style-src 'self'; script-src 'self'; font-src 'self'; connect-src 'self'; frame-ancestors 'none'";

#[derive(Clone)]
pub struct AppState {
    pub exclus: Arc<HashSet<String>>,
    pub data_dir: PathBuf,
    pub limite: Arc<LimiteIp>,
}

impl AppState {
    /// État de test : aucun appel réseau.
    pub fn test() -> Self {
        AppState { exclus: Arc::new(HashSet::new()), data_dir: std::env::temp_dir().join("devstats-tests"), limite: Arc::new(LimiteIp::default()) }
    }
}

async fn securite(req: Request, next: Next) -> Response {
    let mut r = next.run(req).await;
    let h = r.headers_mut();
    h.insert("content-security-policy", HeaderValue::from_static(CSP));
    h.insert("x-content-type-options", HeaderValue::from_static("nosniff"));
    h.insert("referrer-policy", HeaderValue::from_static("strict-origin-when-cross-origin"));
    h.insert("x-frame-options", HeaderValue::from_static("DENY"));
    r
}

pub fn html(code: StatusCode, corps: String) -> Response {
    let mut r = (code, Html(corps)).into_response();
    r.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    r
}

pub fn page_404() -> Response {
    html(StatusCode::NOT_FOUND, layout::message("Introuvable — DevStats", "Page introuvable", html! { p { "Cette page n'existe pas." } }))
}

async fn accueil() -> Response {
    html(StatusCode::OK, accueil::page_accueil("", None))
}

async fn a_propos() -> Response {
    html(
        StatusCode::OK,
        layout::page(
            layout::Page { titre: "À propos — DevStats", description: "D'où viennent les données de DevStats.", chemin: "/a-propos", ..Default::default() },
            html! {
                section.sheet {
                    div.section-top { span.kicker { "À propos" } span.index-mark { "i" } }
                    div.title-row { h2.heading { "À propos" span.point { "." } } p { "DevStats, fait par un développeur pour les développeurs." } }
                    div.texte {
                        p { "DevStats lit l'activité publique d'un compte " a href="https://github.com" { "GitHub" } " (contributions, dépôts, langages, pull requests) et en tire des statistiques, des records et un Wrapped à partager. Le site n'est pas affilié à GitHub." }
                        h3 { "Les données" }
                        ul {
                            li { "Seules les données publiques sont utilisées. Ni e-mail, ni localisation, ni biographie ne sont conservés." }
                            li { "Les contributions privées ne comptent que si le développeur a choisi de les montrer sur son profil GitHub, et seulement en nombre." }
                            li { "L'heure d'activité vient de l'heure des commits, que GitHub donne sans le fuseau du développeur : elle est affichée en heure de Paris et reste approximative." }
                            li { "Le nombre de collaborateurs compte les contributeurs des dépôts où le développeur a commité : c'est une estimation." }
                            li { "Les pages de profil ne sont pas référencées par les moteurs de recherche. Un profil est mis à jour quand il a plus de 24 heures." }
                        }
                        h3 { "Retirer un profil" }
                        p { "Tu ne veux pas que ton profil apparaisse ? Écris via " a href="https://contact.arthurp.fr" { "contact.arthurp.fr" } " en indiquant ton pseudo : il sera retiré." }
                    }
                }
            },
        ),
    )
}

async fn healthz() -> Response {
    let mut r = (StatusCode::OK, "ok\n").into_response();
    r.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    r
}

async fn robots() -> Response {
    ([(header::CONTENT_TYPE, "text/plain; charset=utf-8")], "User-agent: *\nDisallow: /u/\nDisallow: /recherche\nSitemap: https://devstats.arthurp.fr/sitemap.xml\n").into_response()
}

async fn favicon() -> Response {
    ([(header::CONTENT_TYPE, "image/svg+xml"), (header::CACHE_CONTROL, "public, max-age=604800")], include_str!("../../assets/favicon.svg")).into_response()
}

async fn favicon_ico() -> Response {
    (StatusCode::MOVED_PERMANENTLY, [(header::LOCATION, "/favicon.svg")]).into_response()
}

async fn sitemap() -> Response {
    ([(header::CONTENT_TYPE, "application/xml; charset=utf-8")], "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\"><url><loc>https://devstats.arthurp.fr/</loc></url><url><loc>https://devstats.arthurp.fr/a-propos</loc></url></urlset>\n").into_response()
}

pub fn app(state: AppState) -> Router {
    Router::new()
        .route("/", get(accueil))
        .route("/a-propos", get(a_propos))
        .route("/healthz", get(healthz))
        .route("/robots.txt", get(robots))
        .route("/favicon.svg", get(favicon))
        .route("/favicon.ico", get(favicon_ico))
        .route("/sitemap.xml", get(sitemap))
        .route("/assets/{*path}", get(crate::assets::servir))
        .fallback(|| async { page_404() })
        .with_state(state)
        .layer(middleware::from_fn(securite))
}
