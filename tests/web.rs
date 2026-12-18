mod commun;
use commun::*;
use devstats::{app, AppState};

#[tokio::test]
async fn accueil() {
    let (statut, _, corps) = get(&app(AppState::test()), "/").await;
    assert_eq!(statut, 200);
    assert!(corps.contains("DEV<b>STATS.</b>"));
    assert!(corps.contains(r#"action="/recherche""#));
    assert!(corps.contains("https://devstats.arthurp.fr/"));
}

#[tokio::test]
async fn fichiers_techniques() {
    let a = app(AppState::test());
    assert_eq!(get(&a, "/healthz").await.2, "ok\n");
    let (_, _, robots) = get(&a, "/robots.txt").await;
    assert!(robots.contains("Disallow: /u/") && robots.contains("Disallow: /recherche"));
    let (statut, _, svg) = get(&a, "/favicon.svg").await;
    assert_eq!(statut, 200);
    assert!(svg.starts_with("<svg"));
    let (_, _, sitemap) = get(&a, "/sitemap.xml").await;
    assert!(sitemap.contains("https://devstats.arthurp.fr/a-propos"));
    assert_eq!(get(&a, "/a-propos").await.0, 200);
}

#[tokio::test]
async fn page_inconnue() {
    let (statut, _, _) = get(&app(AppState::test()), "/nexiste").await;
    assert_eq!(statut, 404);
}

#[tokio::test]
async fn csp() {
    let r = tower::ServiceExt::oneshot(app(AppState::test()), axum::http::Request::get("/").body(axum::body::Body::empty()).unwrap()).await.unwrap();
    let csp = r.headers().get("content-security-policy").unwrap().to_str().unwrap();
    assert!(csp.contains("default-src 'self'") && csp.contains("avatars.githubusercontent.com"));
}

#[tokio::test]
async fn mes_sites_complet() {
    let (_, _, corps) = get(&app(AppState::test()), "/").await;
    let ordre = ["https://arthurp.fr", "https://portfolio.arthurp.fr", "https://regates.arthurp.fr", "https://sailstats.arthurp.fr", "https://devstats.arthurp.fr", "https://homelab.arthurp.fr", "https://links.arthurp.fr", "https://contact.arthurp.fr", "https://clock.arthurp.fr", "https://gant.arthurp.fr", "https://plugins.arthurp.fr"];
    let i = corps.find(r#"id="mes-sites""#).unwrap();
    let mut pos = i;
    for u in ordre.iter().filter(|u| **u != "https://devstats.arthurp.fr") {
        pos = pos + corps[pos..].find(&format!(r#"href="{u}""#)).unwrap_or_else(|| panic!("{u} absent ou désordre"));
    }
    assert!(corps[i..].contains(r#"aria-current="page""#));
}

#[tokio::test]
async fn pages_legales() {
    let app = app(AppState::test());
    for (chemin, titre) in [("/mentions-legales", "Mentions légales"), ("/confidentialite", "Confidentialité")] {
        let (statut, _, corps) = get(&app, chemin).await;
        assert_eq!(statut, 200, "{chemin}");
        assert!(corps.contains(titre), "{chemin}");
        assert!(corps.contains(r#"href="/mentions-legales""#) && corps.contains(r#"href="/confidentialite""#), "liens du pied absents sur {chemin}");
    }
}
