//! Extraction d'un pseudo GitHub depuis ce que tape le visiteur.

use regex::Regex;
use std::sync::OnceLock;

/// Chemins de github.com qui ne sont pas des comptes.
const RESERVES: &[&str] = &["orgs", "settings", "login", "about", "features", "pricing", "explore", "marketplace", "topics", "trending", "notifications", "new", "search", "sponsors", "enterprise", "collections", "events", "apps", "site", "security", "pulls", "issues", "codespaces", "organizations"];

fn re_login() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"^[a-z\d](?:[a-z\d]|-[a-z\d]){0,38}$").unwrap())
}

/// Pseudo en minuscules, ou `None` si la saisie n'en contient pas un valide.
pub fn login(q: &str) -> Option<String> {
    let mut s = q.trim().to_lowercase();
    for p in ["https://", "http://"] {
        if let Some(r) = s.strip_prefix(p) {
            s = r.to_string();
        }
    }
    if let Some(r) = s.strip_prefix("www.") {
        s = r.to_string();
    }
    let s = if let Some(r) = s.strip_prefix("github.com/") {
        let r = r.split(['?', '#']).next().unwrap_or("");
        r.split('/').next().unwrap_or("").to_string()
    } else if s.contains('/') || s.contains('.') {
        return None;
    } else {
        s.trim_start_matches('@').to_string()
    };
    if s.len() > 39 || RESERVES.contains(&s.as_str()) || !re_login().is_match(&s) {
        return None;
    }
    Some(s)
}
