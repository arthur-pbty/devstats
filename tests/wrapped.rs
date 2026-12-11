mod commun;
use commun::*;
use devstats::model::{EtatCollecte, Profil};
use devstats::stats::{tableau, Donnees, Periode};
use devstats::web::wrapped::{ecrans, Ecran};
use devstats::{app, AppState};

fn cles(v: &[Ecran]) -> Vec<&str> {
    v.iter().map(|e| e.cle).collect()
}

fn auj() -> chrono::NaiveDate {
    chrono::NaiveDate::from_ymd_opt(2026, 12, 11).unwrap()
}

#[test]
fn annee_complete() {
    let s = AppState::test();
    remplir(&s.db, EtatCollecte::Pret, true);
    let p = s.db.profil("arthur-pbty").unwrap();
    let (a, d, det) = (s.db.annees("arthur-pbty"), s.db.depots("arthur-pbty"), s.db.detail("arthur-pbty"));
    let dn = Donnees { profil: &p, annees: &a, depots: &d, detail: det.as_ref(), aujourdhui: auj() };
    let t = tableau(&dn, Periode::Annee(2026));
    let prec = tableau(&dn, Periode::Annee(2025));
    let x = ecrans(&p, &t, Some(&prec), Periode::Annee(2026));
    assert_eq!(cles(&x), vec!["intro", "contributions", "jours", "habitudes", "record", "langage", "depots", "collab", "archetype", "recap"]);
    let c = x.iter().find(|e| e.cle == "contributions").unwrap();
    assert_eq!(c.chiffre.as_deref(), Some("427"));
    assert!(c.detail.as_deref().unwrap().contains("2025"), "{:?}", c.detail);
    let total = tableau(&dn, Periode::Total);
    let y = ecrans(&p, &total, None, Periode::Total);
    let k = cles(&y);
    assert!(k.contains(&"premiere") && k.contains(&"annees"), "{k:?}");
}

#[test]
fn compte_vide() {
    let mut p = Profil::nouveau("vide");
    p.etat = EtatCollecte::Pret;
    let dn = Donnees { profil: &p, annees: &[], depots: &[], detail: None, aujourdhui: auj() };
    let t = tableau(&dn, Periode::Total);
    assert_eq!(cles(&ecrans(&p, &t, None, Periode::Total)), vec!["intro", "recap"]);
}

#[tokio::test]
async fn routes() {
    let s = AppState::test();
    remplir(&s.db, EtatCollecte::Pret, true);
    let a = app(s);
    let (statut, _, c) = get(&a, "/u/arthur-pbty/wrapped/2026").await;
    assert_eq!(statut, 200);
    assert!(c.contains("data-ecran=\"collab\"") && c.contains("noindex"));
    assert!(c.contains("/u/arthur-pbty/carte/2026/langage.png"));
    assert!(c.contains(r#"property="og:image" content="https://devstats.arthurp.fr/u/arthur-pbty/story/2026.png""#));
    assert!(!c.contains(" style=\""));
    assert_eq!(get(&a, "/u/arthur-pbty/wrapped/total").await.0, 200);
    assert_eq!(get(&a, "/u/arthur-pbty/wrapped/1999").await.0, 404);
    assert_eq!(get(&a, "/u/arthur-pbty/wrapped/n-importe").await.0, 404);
    assert_eq!(get(&a, "/u/inconnu/wrapped/2026").await.1, "/u/inconnu");
}
