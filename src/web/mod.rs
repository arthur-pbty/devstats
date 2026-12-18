//! Serveur web : routes, en-têtes de sécurité, état partagé.

pub mod accueil;
pub mod composants;
pub mod graphiques;
pub mod layout;
pub mod legal;
pub mod limite_ip;
pub mod mes_sites;
pub mod profil;
pub mod wrapped;

use crate::collecte::{self, FileCollecte, Refus};
use crate::db::Db;
use crate::http::{ErreurGh, Fetch};
use crate::model::{EtatCollecte, Profil};
use crate::stats::{Donnees, Periode};
use axum::{
    extract::{Path, Query, Request, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    middleware::{self, Next},
    response::{Html, IntoResponse, Redirect, Response},
    routing::{get, post},
    Json, Router,
};
use limite_ip::LimiteIp;
use maud::html;
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;

pub const CSP: &str = "default-src 'self'; img-src 'self' https://avatars.githubusercontent.com data: blob:; style-src 'self'; script-src 'self'; font-src 'self'; connect-src 'self'; frame-ancestors 'none'";

#[derive(Clone)]
pub struct AppState {
    pub db: Db,
    pub gh: Arc<dyn Fetch>,
    pub file: FileCollecte,
    pub exclus: Arc<HashSet<String>>,
    pub data_dir: PathBuf,
    pub limite: Arc<LimiteIp>,
}

/// GitHub qui ne répond jamais (tests).
struct Rien;
#[async_trait::async_trait]
impl Fetch for Rien {
    async fn graphql(&self, _: &str, _: serde_json::Value) -> anyhow::Result<serde_json::Value> {
        Err(ErreurGh::Reseau("hors ligne".into()).into())
    }
    async fn rest(&self, _: &str) -> anyhow::Result<Option<serde_json::Value>> {
        Ok(None)
    }
}

impl AppState {
    pub fn avec(db: Db, gh: Arc<dyn Fetch>, exclus: HashSet<String>, data_dir: PathBuf, collecte_active: bool) -> Self {
        let file = if collecte_active { FileCollecte::demarrer(db.clone(), gh.clone()) } else { FileCollecte::en_attente(db.clone(), gh.clone()) };
        AppState { db, gh, file, exclus: Arc::new(exclus), data_dir, limite: Arc::new(LimiteIp::default()) }
    }

    /// État de test : base en mémoire, aucun appel réseau.
    pub fn test() -> Self {
        Self::avec(Db::memoire(), Arc::new(Rien), HashSet::new(), std::env::temp_dir().join("devstats-tests"), false)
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
    html(StatusCode::NOT_FOUND, layout::message(crate::langue::t("Introuvable — DevStats", "Not found — DevStats"), crate::langue::t("Page introuvable", "Page not found"), html! { p { (crate::langue::t("Cette page n'existe pas.", "This page does not exist.")) } }))
}

async fn accueil() -> Response {
    html(StatusCode::OK, accueil::page_accueil("", None))
}

/// Les pages légales ont un nom par langue : /mentions-legales et /confidentialite, /en/legal-notice et /en/privacy.
/// Le nom de l'autre langue redirige (le middleware de langue remet le préfixe /en).
async fn mentions_legales() -> Response {
    if crate::langue::en() {
        return Redirect::permanent("/legal-notice").into_response();
    }
    html(StatusCode::OK, legal::mentions_legales())
}

async fn confidentialite() -> Response {
    if crate::langue::en() {
        return Redirect::permanent("/privacy").into_response();
    }
    html(StatusCode::OK, legal::confidentialite())
}

async fn legal_notice() -> Response {
    if !crate::langue::en() {
        return Redirect::permanent("/mentions-legales").into_response();
    }
    html(StatusCode::OK, legal::mentions_legales())
}

async fn privacy() -> Response {
    if !crate::langue::en() {
        return Redirect::permanent("/confidentialite").into_response();
    }
    html(StatusCode::OK, legal::confidentialite())
}

async fn a_propos() -> Response {
    html(
        StatusCode::OK,
        layout::page(
            layout::Page { titre: (crate::langue::t("À propos de DevStats : les statistiques GitHub expliquées", "About DevStats: GitHub statistics explained")), description: (crate::langue::t("D'où viennent les données de DevStats, comment les statistiques GitHub sont calculées, et comment faire retirer un profil.", "Where DevStats' data comes from, how the GitHub statistics are worked out, and how to have a profile removed.")), chemin: "/a-propos", ..Default::default() },
            html! {
                section.sheet {
                    div.section-top { span.kicker { (crate::langue::t("À propos", "About")) } span.index-mark { "i" } }
                    div.title-row { h1.heading { (crate::langue::t("À propos", "About")) span.point { "." } } p { (crate::langue::t("DevStats, fait par un développeur pour les développeurs.", "DevStats, made by a developer for developers.")) } }
                    div.texte {
                        p { (crate::langue::t("DevStats lit l'activité publique d'un compte ", "DevStats reads the public activity of a ")) a href="https://github.com" { "GitHub" } (crate::langue::t(" (contributions, dépôts, langages, pull requests) et en tire des statistiques, des records et un Wrapped à partager. Le site n'est pas affilié à GitHub.", " account (contributions, repositories, languages, pull requests) and turns it into statistics, records and a Wrapped to share. The site is not affiliated with GitHub.")) }
                        h3 { (crate::langue::t("Les données", "The data")) }
                        ul {
                            li { (crate::langue::t("Seules les données publiques sont utilisées. Ni e-mail, ni localisation, ni biographie ne sont conservés.", "Only public data is used. No email, location or bio is kept.")) }
                            li { (crate::langue::t("Les contributions privées ne comptent que si le développeur a choisi de les montrer sur son profil GitHub, et seulement en nombre.", "Private contributions only count if the developer chose to show them on their GitHub profile, and only as a number.")) }
                            li { (crate::langue::t("L'heure d'activité vient de l'heure des commits, que GitHub donne sans le fuseau du développeur : elle est affichée en heure de Paris et reste approximative.", "Activity times come from commit times, which GitHub gives without the developer's time zone: they are shown in Paris time and remain approximate.")) }
                            li { (crate::langue::t("Le nombre de collaborateurs compte les contributeurs des dépôts où le développeur a commité : c'est une estimation.", "The number of collaborators counts contributors to the repositories the developer committed to: it is an estimate.")) }
                            li { (crate::langue::t("Les pages de profil ne sont pas référencées par les moteurs de recherche. Un profil est mis à jour quand il a plus de 24 heures.", "Profile pages are not indexed by search engines. A profile is updated when it is more than 24 hours old.")) }
                        }
                        h3 { (crate::langue::t("Retirer un profil", "Removing a profile")) }
                        p { (crate::langue::t("Tu ne veux pas que ton profil apparaisse ? Écris via ", "Don't want your profile to appear? Write via ")) a href="https://contact.arthurp.fr" { "contact.arthurp.fr" } (crate::langue::t(" en indiquant ton pseudo : il sera retiré.", " with your username: it will be removed.")) }
                    }
                }
            },
        ),
    )
}

#[derive(serde::Deserialize)]
struct Q {
    #[serde(default)]
    q: String,
}

async fn rechercher(Query(q): Query<Q>) -> Response {
    if q.q.trim().is_empty() {
        return Redirect::to("/").into_response();
    }
    match crate::recherche::login(&q.q) {
        Some(l) => Redirect::to(&format!("/u/{l}")).into_response(),
        None => html(StatusCode::OK, accueil::page_accueil(q.q.trim(), Some(crate::langue::t("Ce n'est pas un pseudo GitHub valide. Essaie avec ton pseudo (lettres, chiffres et tirets) ou le lien de ton profil, par exemple github.com/torvalds.", "That is not a valid GitHub username. Try your username (letters, digits and hyphens) or your profile link, for example github.com/torvalds.")))),
    }
}

enum Acces {
    Ok(String),
    Refuse(Response),
}

/// Pseudo valide, en minuscules, non retiré.
fn verifier(s: &AppState, login: &str) -> Acces {
    let Some(l) = crate::recherche::login(login) else { return Acces::Refuse(page_404()) };
    if l != login {
        return Acces::Refuse((StatusCode::MOVED_PERMANENTLY, [(header::LOCATION, format!("/u/{l}"))]).into_response());
    }
    if s.exclus.contains(&l) {
        return Acces::Refuse(html(StatusCode::NOT_FOUND, profil::page_message(crate::langue::t("Profil retiré — DevStats", "Profile removed — DevStats"), crate::langue::t("Profil retiré", "Profile removed"), html! { p { (crate::langue::t("Ce profil a été retiré à la demande de son propriétaire.", "This profile was removed at its owner's request.")) } })));
    }
    Acces::Ok(l)
}

/// Profil connu (en lançant une mise à jour s'il a plus de 24 h), ou nouvelle collecte.
fn obtenir(s: &AppState, login: &str, ip: &str) -> Result<Profil, Response> {
    match s.db.profil(login) {
        Some(p) => {
            let vieux = p.maj_le.is_none_or(|m| chrono::Utc::now() - m > chrono::Duration::hours(collecte::FRAICHEUR_H));
            if vieux && matches!(p.etat, EtatCollecte::Pret | EtatCollecte::Jamais | EtatCollecte::Echec(_) | EtatCollecte::Introuvable) {
                let _ = s.file.demander(login, false);
                return Ok(s.db.profil(login).unwrap_or(p));
            }
            Ok(p)
        }
        None => {
            if !s.limite.autoriser(ip) {
                return Err(html(StatusCode::TOO_MANY_REQUESTS, profil::page_message(crate::langue::t("Doucement — DevStats", "Slow down — DevStats"), crate::langue::t("Beaucoup de recherches", "Lots of searches"), html! { p { (crate::langue::t("Tu as lancé beaucoup de nouveaux profils en peu de temps. Réessaie dans une heure.", "You started a lot of new profiles in a short time. Try again in an hour.")) } })));
            }
            match s.file.demander(login, false) {
                Ok(_) => Ok(s.db.profil(login).unwrap_or_else(|| Profil::nouveau(login))),
                Err(_) => Err(html(StatusCode::SERVICE_UNAVAILABLE, profil::page_message(crate::langue::t("Beaucoup de monde — DevStats", "Busy — DevStats"), crate::langue::t("Beaucoup de monde", "Busy right now"), html! { p { (crate::langue::t("Beaucoup de développeurs consultent DevStats en ce moment. Réessaie dans quelques minutes.", "Lots of developers are using DevStats right now. Try again in a few minutes.")) } }))),
            }
        }
    }
}

/// Page d'erreur pour un pseudo sans compte personnel.
fn sans_compte(p: &Profil) -> Option<Response> {
    match p.etat {
        EtatCollecte::Introuvable => Some(html(StatusCode::NOT_FOUND, profil::page_message(crate::langue::t("Introuvable — DevStats", "Not found — DevStats"), crate::langue::t("Compte introuvable", "Account not found"), html! { p { (crate::langue::t("Aucun compte GitHub ne porte le pseudo « ", "No GitHub account has the username “")) (p.login) (crate::langue::t(" ». Vérifie l'orthographe.", "”. Check the spelling.")) } }))),
        EtatCollecte::Organisation => Some(html(StatusCode::NOT_FOUND, profil::page_message(crate::langue::t("Organisation — DevStats", "Organisation — DevStats"), crate::langue::t("C'est une organisation", "This is an organisation"), html! { p { (crate::langue::t("« ", "“")) (p.login) (crate::langue::t(" » est une organisation GitHub, pas un compte personnel : DevStats ne lit que l'activité des développeurs.", "” is a GitHub organisation, not a personal account: DevStats only reads developers' activity.")) } }))),
        _ => None,
    }
}

fn page_profil(s: &AppState, p: &Profil, periode: Periode) -> Response {
    if let Some(r) = sans_compte(p) {
        return r;
    }
    let annees = s.db.annees(&p.login);
    if annees.is_empty() && (en_attente(p)) {
        return html(StatusCode::OK, profil::page_attente(p, s.file.position(&p.login)));
    }
    if let Periode::Annee(a) = periode {
        if !annees.iter().any(|x| x.annee == a) {
            return page_404();
        }
    }
    let depots = s.db.depots(&p.login);
    let detail = s.db.detail(&p.login);
    let d = Donnees { profil: p, annees: &annees, depots: &depots, detail: detail.as_ref(), aujourdhui: profil::aujourdhui() };
    html(StatusCode::OK, profil::page_profil(p, &d, periode, s.file.position(&p.login)))
}

fn en_attente(p: &Profil) -> bool {
    profil::en_cours(&p.etat) || matches!(p.etat, EtatCollecte::Echec(_))
}

async fn route_profil(State(s): State<AppState>, Path(login): Path<String>, h: HeaderMap) -> Response {
    let l = match verifier(&s, &login) { Acces::Ok(l) => l, Acces::Refuse(r) => return r };
    match obtenir(&s, &l, &limite_ip::ip(&h, None)) {
        Ok(p) => page_profil(&s, &p, Periode::Total),
        Err(r) => r,
    }
}

async fn route_annee(State(s): State<AppState>, Path((login, annee)): Path<(String, i32)>) -> Response {
    let l = match verifier(&s, &login) { Acces::Ok(l) => l, Acces::Refuse(r) => return r };
    match s.db.profil(&l) {
        Some(p) => page_profil(&s, &p, Periode::Annee(annee)),
        None => Redirect::to(&format!("/u/{l}")).into_response(),
    }
}

#[derive(serde::Deserialize)]
struct Paire {
    a: Option<i32>,
    b: Option<i32>,
}

async fn route_comparer(State(s): State<AppState>, Path(login): Path<String>, Query(q): Query<Paire>) -> Response {
    let l = match verifier(&s, &login) { Acces::Ok(l) => l, Acces::Refuse(r) => return r };
    let Some(p) = s.db.profil(&l) else { return Redirect::to(&format!("/u/{l}")).into_response() };
    if let Some(r) = sans_compte(&p) {
        return r;
    }
    let annees = s.db.annees(&l);
    let liste: Vec<i32> = annees.iter().map(|a| a.annee).collect();
    let (a, b) = match (q.a, q.b) {
        (Some(a), Some(b)) if liste.contains(&a) && liste.contains(&b) => (a, b),
        (Some(_), _) | (_, Some(_)) => return page_404(),
        _ => match liste.as_slice() {
            [.., a, b] => (*a, *b),
            _ => (0, 0),
        },
    };
    let depots = s.db.depots(&l);
    let d = Donnees { profil: &p, annees: &annees, depots: &depots, detail: None, aujourdhui: profil::aujourdhui() };
    let c = (liste.len() >= 2).then(|| crate::stats::comparer(&d, a, b));
    html(StatusCode::OK, profil::page_comparer(&p, &liste, c.as_ref()))
}

async fn route_wrapped(State(s): State<AppState>, Path((login, cle)): Path<(String, String)>) -> Response {
    let l = match verifier(&s, &login) { Acces::Ok(l) => l, Acces::Refuse(r) => return r };
    let Some(p) = s.db.profil(&l) else { return Redirect::to(&format!("/u/{l}")).into_response() };
    if let Some(r) = sans_compte(&p) {
        return r;
    }
    let Some(periode) = wrapped::cle_periode(&cle) else { return page_404() };
    let annees = s.db.annees(&l);
    if let Periode::Annee(a) = periode {
        if !annees.iter().any(|x| x.annee == a) {
            return page_404();
        }
    }
    let depots = s.db.depots(&l);
    let detail = s.db.detail(&l);
    let d = Donnees { profil: &p, annees: &annees, depots: &depots, detail: detail.as_ref(), aujourdhui: profil::aujourdhui() };
    let t = crate::stats::tableau(&d, periode);
    let prec = match periode { Periode::Annee(a) => Some(crate::stats::tableau(&d, Periode::Annee(a - 1))), Periode::Total => None };
    let e = wrapped::ecrans(&p, &t, prec.as_ref(), periode);
    let cartes: Vec<&str> = crate::images::CARTES.iter().copied().filter(|c| crate::images::carte_svg(c, &p, &t, periode, &annees).is_some()).collect();
    html(StatusCode::OK, wrapped::page(&p, &e, periode, &cartes))
}

/// Délai avant un nouvel essai quand le téléchargement de l'avatar a échoué.
const AVATAR_REESSAI: std::time::Duration = std::time::Duration::from_secs(3600);

/// Avatar du profil, téléchargé une fois puis lu sur disque ; après un échec, nouvel essai au plus une fois par heure.
/// Renvoie aussi une étiquette qui distingue, dans le cache des stories, une image avec avatar d'une image aux initiales.
async fn avatar(s: &AppState, p: &Profil) -> (Option<Vec<u8>>, String) {
    let Some(url) = p.avatar.as_deref().filter(|u| u.starts_with(crate::http::AVATARS)) else { return (None, "i".into()) };
    let dossier = s.data_dir.join("avatars");
    let version = p.maj_le.map(|m| m.timestamp()).unwrap_or(0);
    let chemin = dossier.join(format!("{}-{version}", p.login));
    let echec = dossier.join(format!("{}-{version}.echec", p.login));
    if let Ok(o) = std::fs::read(&chemin) {
        if !o.is_empty() {
            return (Some(o), "a".into());
        }
    }
    let date_echec = |f: &std::path::Path| std::fs::metadata(f).and_then(|m| m.modified()).ok();
    if let Some(t) = date_echec(&echec) {
        if t.elapsed().map(|e| e < AVATAR_REESSAI).unwrap_or(true) {
            let n = t.duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
            return (None, format!("i{n}"));
        }
    }
    let sep = if url.contains('?') { '&' } else { '?' };
    let o = s.gh.avatar(&format!("{url}{sep}s=256")).await;
    let _ = std::fs::create_dir_all(&dossier);
    match o {
        Some(o) => {
            let _ = std::fs::write(&chemin, &o);
            let _ = std::fs::remove_file(&echec);
            (Some(o), "a".into())
        }
        None => {
            let _ = std::fs::write(&echec, b"");
            let n = date_echec(&echec).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0);
            (None, format!("i{n}"))
        }
    }
}

enum Image {
    Story,
    Carte(String),
}

/// `suite` : la fin du chemin après `/u/{login}/`, reprise telle quelle dans la redirection de casse.
async fn image(s: AppState, login: String, cle: String, quoi: Image, suite: String) -> Response {
    if let Some(l) = crate::recherche::login(&login).filter(|l| *l != login) {
        if !suite.chars().all(|c| c.is_ascii_alphanumeric() || "/-._".contains(c)) {
            return page_404();
        }
        return (StatusCode::MOVED_PERMANENTLY, [(header::LOCATION, format!("/u/{l}/{suite}"))]).into_response();
    }
    let l = match verifier(&s, &login) { Acces::Ok(l) => l, Acces::Refuse(r) => return r };
    let Some(p) = s.db.profil(&l) else { return page_404() };
    if sans_compte(&p).is_some() {
        return page_404();
    }
    let Some(periode) = wrapped::cle_periode(&cle) else { return page_404() };
    let annees = s.db.annees(&l);
    if let Periode::Annee(a) = periode {
        if !annees.iter().any(|x| x.annee == a) {
            return page_404();
        }
    }
    if let Image::Carte(c) = &quoi {
        if !crate::images::CARTES.contains(&c.as_str()) {
            return page_404();
        }
    }
    let version = p.maj_le.map(|m| m.timestamp()).unwrap_or(0);
    let nom = match &quoi { Image::Story => "story".to_string(), Image::Carte(c) => format!("carte-{c}") };
    let detail = s.db.detail(&l);
    let dossier = s.data_dir.join("images");
    let avatar = match &quoi { Image::Story => Some(avatar(&s, &p).await), Image::Carte(_) => None };
    let etiquette = avatar.as_ref().map(|a| format!("-{}", a.1)).unwrap_or_default();
    // La langue fait partie du nom : la story anglaise n'est pas la française.
    let langue = crate::langue::t("fr", "en");
    let chemin = dossier.join(format!("{l}-{nom}-{cle}-{version}-{}{etiquette}-{langue}.png", detail.is_some() as u8));
    let octets = match std::fs::read(&chemin) {
        Ok(o) => o,
        Err(_) => {
            let depots = s.db.depots(&l);
            let d = Donnees { profil: &p, annees: &annees, depots: &depots, detail: detail.as_ref(), aujourdhui: profil::aujourdhui() };
            let t = crate::stats::tableau(&d, periode);
            let svg = match &quoi {
                Image::Story => crate::images::story_svg(&p, &t, periode, &annees, avatar.as_ref().and_then(|a| a.0.as_deref())),
                Image::Carte(c) => match crate::images::carte_svg(c, &p, &t, periode, &annees) {
                    Some(x) => x,
                    None => return page_404(),
                },
            };
            match tokio::task::spawn_blocking(move || crate::images::png(&svg)).await {
                Ok(Ok(o)) => {
                    let _ = std::fs::create_dir_all(&dossier);
                    let _ = std::fs::write(&chemin, &o);
                    o
                }
                _ => return html(StatusCode::INTERNAL_SERVER_ERROR, "erreur de rendu".into()),
            }
        }
    };
    ([(header::CONTENT_TYPE, "image/png"), (header::CACHE_CONTROL, "public, max-age=3600")], octets).into_response()
}

async fn route_story(State(s): State<AppState>, Path((login, fichier)): Path<(String, String)>) -> Response {
    let Some(cle) = fichier.strip_suffix(".png") else { return page_404() };
    let suite = format!("story/{fichier}");
    image(s, login, cle.to_string(), Image::Story, suite).await
}

async fn route_carte(State(s): State<AppState>, Path((login, cle, fichier)): Path<(String, String, String)>) -> Response {
    let Some(c) = fichier.strip_suffix(".png") else { return page_404() };
    let suite = format!("carte/{cle}/{fichier}");
    image(s, login, cle, Image::Carte(c.to_string()), suite).await
}

async fn route_etat(State(s): State<AppState>, Path(login): Path<String>) -> Response {
    let l = match verifier(&s, &login) { Acces::Ok(l) => l, Acces::Refuse(r) => return r };
    let p = s.db.profil(&l);
    let position = s.file.position(&l);
    let etat = p.as_ref().map(|p| p.etat.clone()).unwrap_or(EtatCollecte::Jamais);
    let mut r = Json(serde_json::json!({
        "etat": etat,
        "texte": profil::libelle_etat(&etat, position),
        "en_cours": profil::en_cours(&etat),
        "position": position,
        "annees": s.db.annees(&l).len(),
        "detail": s.db.detail(&l).is_some(),
    }))
    .into_response();
    r.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    r
}

async fn route_maj(State(s): State<AppState>, Path(login): Path<String>) -> Response {
    let l = match verifier(&s, &login) { Acces::Ok(l) => l, Acces::Refuse(r) => return r };
    if s.db.profil(&l).is_none() {
        return Redirect::to(&format!("/u/{l}")).into_response();
    }
    match s.file.demander(&l, true) {
        Ok(_) => Redirect::to(&format!("/u/{l}")).into_response(),
        Err(Refus::TropRecent) => html(StatusCode::TOO_MANY_REQUESTS, profil::page_message(crate::langue::t("Déjà à jour — DevStats", "Already up to date — DevStats"), crate::langue::t("Déjà à jour", "Already up to date"), html! { p { (crate::langue::t("Ce profil a été mis à jour il y a moins d'une heure. ", "This profile was updated less than an hour ago. ")) a href={ (crate::langue::p()) "/u/" (l) } { (crate::langue::t("Revenir au profil", "Back to the profile")) } } })),
        Err(Refus::FilePleine) => html(StatusCode::SERVICE_UNAVAILABLE, profil::page_message(crate::langue::t("Beaucoup de monde — DevStats", "Busy — DevStats"), crate::langue::t("Beaucoup de monde", "Busy right now"), html! { p { (crate::langue::t("Réessaie dans quelques minutes.", "Try again in a few minutes.")) } })),
    }
}

async fn healthz(State(s): State<AppState>) -> Response {
    let (code, texte) = if !s.db.ping() {
        (StatusCode::SERVICE_UNAVAILABLE, "base de données indisponible\n")
    } else if s.file.sante().jeton_refuse {
        (StatusCode::SERVICE_UNAVAILABLE, "jeton GitHub refusé\n")
    } else {
        (StatusCode::OK, "ok\n")
    };
    let mut r = (code, texte).into_response();
    r.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    r
}

async fn robots() -> Response {
    ([(header::CONTENT_TYPE, "text/plain; charset=utf-8")], "User-agent: *\nDisallow: /u/\nDisallow: /recherche\nDisallow: /en/u/\nDisallow: /en/recherche\nSitemap: https://devstats.arthurp.fr/sitemap.xml\n").into_response()
}

async fn favicon() -> Response {
    ([(header::CONTENT_TYPE, "image/svg+xml"), (header::CACHE_CONTROL, "public, max-age=604800")], include_str!("../../assets/favicon.svg")).into_response()
}

async fn favicon_ico() -> Response {
    (StatusCode::MOVED_PERMANENTLY, [(header::LOCATION, "/favicon.svg")]).into_response()
}

/// Date de démarrage du conteneur, c'est-à-dire du dernier déploiement : l'accueil et « À propos »
/// sont embarqués dans le binaire et ne changent qu'à une mise à jour.
static DEMARRAGE: std::sync::LazyLock<chrono::NaiveDate> = std::sync::LazyLock::new(|| chrono::Utc::now().date_naive());

async fn sitemap() -> Response {
    let d = *DEMARRAGE;
    let mut corps = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\" xmlns:xhtml=\"http://www.w3.org/1999/xhtml\">");
    for fr in ["/", "/a-propos", "/mentions-legales", "/confidentialite"] {
        let (fr, en) = crate::langue::alterne(fr);
        for loc in [&fr, &en] {
            corps += &format!(
                "<url><loc>{s}{loc}</loc><lastmod>{d}</lastmod><xhtml:link rel=\"alternate\" hreflang=\"fr\" href=\"{s}{fr}\"/><xhtml:link rel=\"alternate\" hreflang=\"en\" href=\"{s}{en}\"/><xhtml:link rel=\"alternate\" hreflang=\"x-default\" href=\"{s}{fr}\"/></url>",
                s = crate::SITE
            );
        }
    }
    corps += "</urlset>\n";
    ([(header::CONTENT_TYPE, "application/xml; charset=utf-8")], corps).into_response()
}

/// Le site entier : le middleware de langue retire le préfixe /en avant le routage, puis les routes communes.
pub fn app(state: AppState) -> Router {
    Router::new().fallback_service(routes(state)).layer(middleware::from_fn(crate::langue::middleware))
}

fn routes(state: AppState) -> Router {
    std::sync::LazyLock::force(&DEMARRAGE);
    Router::new()
        .route("/", get(accueil))
        .route("/a-propos", get(a_propos))
        .route("/mentions-legales", get(mentions_legales))
        .route("/confidentialite", get(confidentialite))
        .route("/legal-notice", get(legal_notice))
        .route("/privacy", get(privacy))
        .route("/recherche", get(rechercher))
        .route("/u/{login}", get(route_profil))
        .route("/u/{login}/annee/{annee}", get(route_annee))
        .route("/u/{login}/comparer", get(route_comparer))
        .route("/u/{login}/etat", get(route_etat))
        .route("/u/{login}/wrapped/{cle}", get(route_wrapped))
        .route("/u/{login}/story/{fichier}", get(route_story))
        .route("/u/{login}/carte/{cle}/{fichier}", get(route_carte))
        .route("/u/{login}/maj", post(route_maj))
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
