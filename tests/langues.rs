//! Version anglaise : pages sous /en/, liens, redirections, hreflang et textes traduits.
mod commun;
use commun::*;
use devstats::model::EtatCollecte;
use devstats::{app, AppState};

#[tokio::test]
async fn accueil_anglais() {
    let a = app(AppState::test());
    let (statut, _, corps) = get(&a, "/en/").await;
    assert_eq!(statut, 200);
    assert!(corps.contains(r#"<html lang="en">"#));
    assert!(corps.contains("See my stats"));
    assert!(corps.contains(r#"action="/en/recherche""#));
    assert!(corps.contains(r#"<link rel="canonical" href="https://devstats.arthurp.fr/en/">"#));
    assert!(corps.contains(r#"hreflang="fr" href="https://devstats.arthurp.fr/""#));
    assert!(corps.contains(r#"hreflang="x-default" href="https://devstats.arthurp.fr/""#));
    assert!(corps.contains(r#"class="lang-switch" href="/""#));
    assert!(corps.contains("og/card-en"));
    assert!(corps.contains("https://regates.arthurp.fr/en/"), "les autres sites pointent vers leur version anglaise");
    assert!(!corps.contains("Voir mes stats"));
    // Le français garde ses adresses et propose l'anglais.
    let (_, _, fr) = get(&a, "/").await;
    assert!(fr.contains(r#"<html lang="fr">"#) && fr.contains(r#"class="lang-switch" href="/en/""#));
    assert!(fr.contains(r#"hreflang="en" href="https://devstats.arthurp.fr/en/""#));
}

#[tokio::test]
async fn redirections_et_legal() {
    let a = app(AppState::test());
    let (statut, loc, _) = get(&a, "/en").await;
    assert_eq!((statut, loc.as_str()), (308, "/en/"));
    assert_eq!(get(&a, "/en/legal-notice").await.0, 200);
    assert!(get(&a, "/en/privacy").await.2.contains("lang-hint-dismissed"));
    assert!(get(&a, "/confidentialite").await.2.contains("lang-hint-dismissed"));
    assert_eq!(get(&a, "/en/mentions-legales").await.1, "/en/legal-notice");
    assert_eq!(get(&a, "/legal-notice").await.1, "/mentions-legales");
    let (statut, _, corps) = get(&a, "/en/nothing-here").await;
    assert_eq!(statut, 404);
    assert!(corps.contains("Page not found"));
    // Recherche : la redirection garde la langue.
    assert_eq!(get(&a, "/en/recherche?q=torvalds").await.1, "/en/u/torvalds");
    let (_, _, robots) = get(&a, "/robots.txt").await;
    assert!(robots.contains("Disallow: /en/u/"));
    let (_, _, sitemap) = get(&a, "/sitemap.xml").await;
    assert!(sitemap.contains("<loc>https://devstats.arthurp.fr/en/a-propos</loc>") && sitemap.contains("hreflang=\"x-default\""));
}

#[tokio::test]
async fn content_language() {
    let r = tower::ServiceExt::oneshot(app(AppState::test()), axum::http::Request::get("/en/a-propos").body(axum::body::Body::empty()).unwrap()).await.unwrap();
    assert_eq!(r.headers().get("content-language").unwrap(), "en");
    let r = tower::ServiceExt::oneshot(app(AppState::test()), axum::http::Request::get("/a-propos").body(axum::body::Body::empty()).unwrap()).await.unwrap();
    assert_eq!(r.headers().get("content-language").unwrap(), "fr");
}

#[tokio::test]
async fn profil_et_wrapped_en_anglais() {
    let s = AppState::test();
    remplir(&s.db, EtatCollecte::Pret, true);
    let a = app(s);
    let (statut, _, corps) = get(&a, "/en/u/arthur-pbty").await;
    assert_eq!(statut, 200);
    assert!(corps.contains("Overview") && corps.contains("Favourite language") && corps.contains("Year after year"));
    assert!(corps.contains(r#"href="/en/u/arthur-pbty/wrapped/total""#));
    assert!(corps.contains(r#"class="lang-switch" href="/u/arthur-pbty""#));
    for mot in ["Statistiques générales", "Langage favori", "dépôts publics", "Mettre à jour"] {
        assert!(!corps.contains(mot), "reste en français : {mot}");
    }
    let (statut, _, w) = get(&a, "/en/u/arthur-pbty/wrapped/total").await;
    assert_eq!(statut, 200);
    assert!(w.contains(r#"<html lang="en">"#) && w.contains("Your whole story on GitHub") && w.contains("/en/u/arthur-pbty/story/total.png"));
    // Le profil français reste en français.
    let (_, _, fr) = get(&a, "/u/arthur-pbty").await;
    assert!(fr.contains("Statistiques générales") && !fr.contains("Overview"));
}

#[tokio::test]
async fn formats_anglais() {
    use devstats::langue::{avec, Langue};
    use devstats::web::composants::{dates, milliers, ordinal};
    let d = chrono::NaiveDate::from_ymd_opt(2026, 3, 2).unwrap();
    let (m, o, j) = avec(Langue::En, async { (milliers(1234567), ordinal(22), dates(d, d)) }).await;
    assert_eq!((m.as_str(), o.as_str(), j.as_str()), ("1,234,567", "22nd", "Mar 2, 2026"));
    assert_eq!(milliers(1234), "1\u{202f}234");
    assert_eq!(ordinal(1), "1er");
}

/// assets/js/profil.js lit `form.langage` : le nom du champ ne doit pas être traduit.
#[tokio::test]
async fn filtre_des_depots_dans_les_deux_langues() {
    let s = AppState::test();
    remplir(&s.db, EtatCollecte::Pret, true);
    let a = app(s);
    for chemin in ["/u/arthur-pbty", "/en/u/arthur-pbty"] {
        let (_, _, corps) = get(&a, chemin).await;
        assert!(corps.contains(r#"<select name="langage">"#), "{chemin}");
    }
}
