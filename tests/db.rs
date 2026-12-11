use chrono::{NaiveDate, TimeZone, Utc};
use devstats::db::Db;
use devstats::model::*;

fn profil(login: &str, etat: EtatCollecte) -> Profil {
    let mut p = Profil::nouveau(login);
    p.etat = etat;
    p
}

#[test]
fn profil_aller_retour() {
    let db = Db::memoire();
    assert!(db.ping());
    assert!(db.profil("x").is_none());
    let mut p = profil("arthur-pbty", EtatCollecte::Pret);
    p.nom = Some("Arthur".into());
    p.annees = vec![2024, 2025];
    p.maj_le = Some(Utc::now());
    db.ecrire_profil(&p);
    assert_eq!(db.profil("arthur-pbty"), Some(p));
}

#[test]
fn annees_triees_et_remplacees() {
    let db = Db::memoire();
    let mut a = Annee::vide(2025);
    a.jours = vec![(NaiveDate::from_ymd_opt(2025, 1, 1).unwrap(), 3)];
    a.commits = 3;
    db.ecrire_annee("u", &a);
    db.ecrire_annee("u", &Annee::vide(2024));
    a.commits = 4;
    db.ecrire_annee("u", &a);
    let v = db.annees("u");
    assert_eq!(v.iter().map(|a| a.annee).collect::<Vec<_>>(), vec![2024, 2025]);
    assert_eq!(v[1].commits, 4);
}

#[test]
fn depots_detail() {
    let db = Db::memoire();
    let d = Depot { nom_complet: "u/r".into(), proprio: "u".into(), etoiles: 5, cree_le: Utc.with_ymd_and_hms(2020, 1, 1, 0, 0, 0).unwrap(), ..Depot::vide() };
    db.ecrire_depots("u", std::slice::from_ref(&d));
    assert_eq!(db.depots("u"), vec![d]);
    db.ecrire_depots("u", &[]);
    assert!(db.depots("u").is_empty());
    assert!(db.detail("u").is_none());
    let det = Detail { prs_externes: 2, ..Detail::default() };
    db.ecrire_detail("u", &det);
    assert_eq!(db.detail("u"), Some(det));
}

#[test]
fn profils_en_cours() {
    let db = Db::memoire();
    db.ecrire_profil(&profil("a", EtatCollecte::EnFile));
    db.ecrire_profil(&profil("b", EtatCollecte::Rapide));
    db.ecrire_profil(&profil("c", EtatCollecte::Detail { faits: 1, total: 3 }));
    db.ecrire_profil(&profil("d", EtatCollecte::Pause { reprise: Utc::now() }));
    db.ecrire_profil(&profil("e", EtatCollecte::Pret));
    db.ecrire_profil(&profil("f", EtatCollecte::Echec("x".into())));
    let mut v = db.profils_en_cours();
    v.sort();
    assert_eq!(v, vec!["a", "b", "c", "d"]);
}
