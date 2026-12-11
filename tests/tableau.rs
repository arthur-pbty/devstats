mod commun;
use commun::*;
use devstats::model::EtatCollecte;
use devstats::{app, AppState};

fn etat_rempli(etat: EtatCollecte, detail: bool) -> (AppState, axum::Router) {
    let s = AppState::test();
    remplir(&s.db, etat, detail);
    let a = app(s.clone());
    (s, a)
}

#[tokio::test]
async fn recherche() {
    let a = app(AppState::test());
    assert_eq!(get(&a, "/recherche?q=https://github.com/Arthur-PBTY").await.0, 303);
    assert_eq!(get(&a, "/recherche?q=https://github.com/Arthur-PBTY").await.1, "/u/arthur-pbty");
    assert_eq!(get(&a, "/recherche?q=%40torvalds").await.1, "/u/torvalds");
    let (statut, _, corps) = get(&a, "/recherche?q=pas%20un%20pseudo").await;
    assert_eq!(statut, 200);
    assert!(corps.contains("role=\"alert\"") && corps.contains("pas un pseudo"));
    assert_eq!(get(&a, "/recherche?q=").await.1, "/");
}

#[tokio::test]
async fn casse_et_pseudo_invalide() {
    let a = app(AppState::test());
    let (statut, ou, _) = get(&a, "/u/Arthur-PBTY").await;
    assert_eq!((statut, ou.as_str()), (301, "/u/arthur-pbty"));
    assert_eq!(get(&a, "/u/pas--valide").await.0, 404);
}

#[tokio::test]
async fn profil_pret() {
    let (_, a) = etat_rempli(EtatCollecte::Pret, true);
    let (statut, _, c) = get(&a, "/u/arthur-pbty").await;
    assert_eq!(statut, 200);
    for id in ["generales", "habitudes", "langages", "depots", "collaborations", "records", "progression"] {
        assert!(c.contains(&format!("id=\"{id}\"")), "section {id} absente");
    }
    assert!(c.contains(r#"<meta name="robots" content="noindex">"#));
    assert!(c.contains("class=\"chaleur\""));
    assert!(c.contains("arthur-pbty/regates"));
    assert!(c.contains("https://avatars.githubusercontent.com/"));
    assert!(c.contains("/u/arthur-pbty/wrapped/"));
    assert!(!c.contains(" style=\""), "pas de style en ligne (CSP)");
}

#[tokio::test]
async fn profil_annee_et_comparaison() {
    let (_, a) = etat_rempli(EtatCollecte::Pret, true);
    let (statut, _, c) = get(&a, "/u/arthur-pbty/annee/2026").await;
    assert_eq!(statut, 200);
    assert!(c.contains("2026") && c.contains("class=\"chaleur\""));
    assert_eq!(get(&a, "/u/arthur-pbty/annee/1999").await.0, 404);
    let (statut, _, c) = get(&a, "/u/arthur-pbty/comparer?a=2025&b=2026").await;
    assert_eq!(statut, 200);
    assert!(c.contains("2025") && c.contains("2026") && c.contains("Contributions"));
    assert_eq!(get(&a, "/u/arthur-pbty/comparer").await.0, 200);
}

#[tokio::test]
async fn collaborations_en_cours() {
    let (_, a) = etat_rempli(EtatCollecte::Detail { faits: 3, total: 40 }, false);
    let (statut, _, c) = get(&a, "/u/arthur-pbty").await;
    assert_eq!(statut, 200);
    let i = c.find("id=\"collaborations\"").unwrap();
    assert!(c[i..].contains("en cours"));
    assert!(c.contains("data-etat=\"arthur-pbty\""));
}

#[tokio::test]
async fn etat_json() {
    let (_, a) = etat_rempli(EtatCollecte::Rapide, false);
    let (statut, ct, c) = get(&a, "/u/arthur-pbty/etat").await;
    assert_eq!(statut, 200);
    assert!(ct.starts_with("application/json"));
    let v: serde_json::Value = serde_json::from_str(&c).unwrap();
    assert_eq!(v["en_cours"], true);
    assert_eq!(v["annees"], 2);
    assert_eq!(v["detail"], false);
}

#[tokio::test]
async fn exclu_introuvable_organisation() {
    let mut s = AppState::test();
    s.exclus = std::sync::Arc::new(["arthur-pbty".to_string()].into());
    remplir(&s.db, EtatCollecte::Pret, true);
    let mut p = devstats::model::Profil::nouveau("github");
    p.etat = EtatCollecte::Organisation;
    p.maj_le = Some(chrono::Utc::now());
    s.db.ecrire_profil(&p);
    let mut q = devstats::model::Profil::nouveau("zz-personne");
    q.etat = EtatCollecte::Introuvable;
    q.maj_le = Some(chrono::Utc::now());
    s.db.ecrire_profil(&q);
    let a = app(s);
    assert_eq!(get(&a, "/u/arthur-pbty").await.0, 404);
    let (statut, _, c) = get(&a, "/u/github").await;
    assert_eq!(statut, 404);
    assert!(c.contains("organisation"));
    assert_eq!(get(&a, "/u/zz-personne").await.0, 404);
}

#[tokio::test]
async fn nouveau_profil_en_attente_et_limite_ip() {
    let a = app(AppState::test());
    let (statut, _, c) = get_ip(&a, "/u/nouveau0", "9.9.9.9").await;
    assert_eq!(statut, 200);
    assert!(c.contains("data-etat=\"nouveau0\""));
    for i in 1..10 {
        assert_eq!(get_ip(&a, &format!("/u/nouveau{i}"), "9.9.9.9").await.0, 200);
    }
    assert_eq!(get_ip(&a, "/u/nouveau10", "9.9.9.9").await.0, 429);
    // un profil déjà connu reste accessible
    assert_eq!(get_ip(&a, "/u/nouveau3", "9.9.9.9").await.0, 200);
}

#[tokio::test]
async fn mise_a_jour_trop_recente() {
    let (_, a) = etat_rempli(EtatCollecte::Pret, true);
    let r = axum::http::Request::post("/u/arthur-pbty/maj").body(axum::body::Body::empty()).unwrap();
    assert_eq!(requete(&a, r).await.0, 429);
}
