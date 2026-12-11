use chrono::{Datelike, NaiveDate, TimeZone, Utc, Weekday};
use devstats::model::*;
use devstats::stats::{calendrier, comparer, tableau, Donnees, Periode};

fn d(a: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(a, m, j).unwrap()
}

/// Année complète à 0, puis valeurs données.
fn annee(a: i32, jours: &[(NaiveDate, u32)]) -> Annee {
    let mut x = Annee::vide(a);
    let mut j = d(a, 1, 1);
    while j.year() == a {
        x.jours.push((j, jours.iter().find(|(k, _)| *k == j).map(|v| v.1).unwrap_or(0)));
        j = j.succ_opt().unwrap();
    }
    x
}

fn profil() -> Profil {
    let mut p = Profil::nouveau("moi");
    p.etat = EtatCollecte::Pret;
    p
}

fn depot(nom: &str, etoiles: u32, forks: u32, langage: &str, octets: u64, cree: i32) -> Depot {
    Depot {
        nom_complet: format!("moi/{nom}"),
        proprio: "moi".into(),
        etoiles,
        forks,
        langage: Some(langage.into()),
        langages: vec![(langage.into(), octets)],
        cree_le: Utc.with_ymd_and_hms(cree, 3, 1, 12, 0, 0).unwrap(),
        commits_total: etoiles * 10,
        ..Depot::vide()
    }
}

#[test]
fn serie_a_cheval_sur_deux_annees() {
    let jours = vec![(d(2024, 12, 30), 1), (d(2024, 12, 31), 2), (d(2025, 1, 1), 1), (d(2025, 1, 2), 5), (d(2025, 1, 3), 0), (d(2025, 1, 4), 1)];
    let (n, bornes) = calendrier::serie_max(&jours);
    assert_eq!(n, 4);
    assert_eq!(bornes, Some((d(2024, 12, 30), d(2025, 1, 2))));
}

#[test]
fn serie_par_le_29_fevrier() {
    let jours = vec![(d(2024, 2, 27), 1), (d(2024, 2, 28), 1), (d(2024, 2, 29), 1), (d(2024, 3, 1), 1)];
    assert_eq!(calendrier::serie_max(&jours).0, 4);
    let trou = vec![(d(2024, 2, 28), 1), (d(2024, 3, 1), 1)];
    assert_eq!(calendrier::serie_max(&trou).0, 1);
}

#[test]
fn heures_de_paris_au_changement_d_heure() {
    assert_eq!(calendrier::heure_paris(Utc.with_ymd_and_hms(2026, 3, 29, 0, 30, 0).unwrap()), (Weekday::Sun, 1));
    assert_eq!(calendrier::heure_paris(Utc.with_ymd_and_hms(2026, 3, 29, 1, 30, 0).unwrap()), (Weekday::Sun, 3));
    assert_eq!(calendrier::heure_paris(Utc.with_ymd_and_hms(2026, 10, 25, 0, 30, 0).unwrap()), (Weekday::Sun, 2));
    assert_eq!(calendrier::heure_paris(Utc.with_ymd_and_hms(2026, 12, 31, 23, 30, 0).unwrap()), (Weekday::Fri, 0));
}

#[test]
fn compte_vide() {
    let p = profil();
    let dn = Donnees { profil: &p, annees: &[], depots: &[], detail: None, aujourdhui: d(2026, 12, 11) };
    let t = tableau(&dn, Periode::Total);
    assert_eq!(t.generales.contributions, 0);
    assert_eq!(t.generales.serie, 0);
    assert_eq!(t.generales.moyenne_jour, 0.0);
    assert_eq!(t.habitudes.jour_favori, None);
    assert_eq!(t.habitudes.plus_grosse_journee, None);
    assert_eq!(t.langages.favori, None);
    assert!(t.depots.plus_etoile.is_none());
    assert!(t.collab.is_none());
    let a = [annee(2026, &[])];
    let dn = Donnees { annees: &a, ..dn };
    let t = tableau(&dn, Periode::Annee(2026));
    assert_eq!(t.generales.jours_actifs, 0);
    assert!(t.progression.evolution.iter().all(|(_, p)| p.is_none_or(|p| p.is_finite())));
}

#[test]
fn habitudes_et_generales() {
    let p = profil();
    // 2026-01-03 samedi, 2026-01-05 lundi, 2026-01-06 mardi
    let a = [annee(2025, &[(d(2025, 6, 2), 2)]), annee(2026, &[(d(2026, 1, 3), 4), (d(2026, 1, 5), 10), (d(2026, 1, 6), 6)])];
    let dn = Donnees { profil: &p, annees: &a, depots: &[], detail: None, aujourdhui: d(2026, 12, 31) };
    let t = tableau(&dn, Periode::Total);
    assert_eq!(t.generales.contributions, 22);
    assert_eq!(t.generales.jours_actifs, 4);
    assert_eq!(t.generales.serie, 2);
    assert_eq!(t.generales.annee_record, Some((2026, 20)));
    assert_eq!(t.habitudes.jour_favori, Some(Weekday::Mon));
    assert_eq!(t.habitudes.par_jour[0], 12);
    assert_eq!(t.habitudes.weekend, (4, 4.0 / 22.0 * 100.0));
    assert_eq!(t.habitudes.plus_grosse_journee, Some((d(2026, 1, 5), 10)));
    assert_eq!(t.habitudes.mois_record, Some((2026, 1, 20)));
    assert_eq!(t.habitudes.par_mois[0], 20);
    // moyenne : 22 contributions du 2025-06-02 au 2026-12-31 inclus
    let jours = (d(2026, 12, 31) - d(2025, 6, 2)).num_days() as f64 + 1.0;
    assert!((t.generales.moyenne_jour - 22.0 / jours).abs() < 1e-9);
    let t26 = tableau(&dn, Periode::Annee(2026));
    assert_eq!(t26.generales.contributions, 20);
    assert_eq!(t26.generales.serie, 2);
}

#[test]
fn heure_favorite_avec_assez_de_commits() {
    let p = profil();
    let peu: Vec<Commit> = (0..19).map(|i| Commit { depot: "moi/a".into(), date: Utc.with_ymd_and_hms(2026, 5, 1 + i, 21, 0, 0).unwrap() }).collect();
    let det = Detail { commits: peu.clone(), ..Detail::default() };
    let dn = Donnees { profil: &p, annees: &[], depots: &[], detail: Some(&det), aujourdhui: d(2026, 12, 31) };
    assert_eq!(tableau(&dn, Periode::Total).habitudes.heure_favorite, None);
    let mut assez = peu;
    assez.push(Commit { depot: "moi/a".into(), date: Utc.with_ymd_and_hms(2026, 5, 25, 9, 0, 0).unwrap() });
    let det = Detail { commits: assez, ..Detail::default() };
    let dn = Donnees { detail: Some(&det), ..dn };
    // 21 h UTC en mai = 23 h à Paris
    assert_eq!(tableau(&dn, Periode::Total).habitudes.heure_favorite, Some(23));
    assert_eq!(tableau(&dn, Periode::Annee(2025)).habitudes.heure_favorite, None);
}

#[test]
fn langages_et_depots() {
    let p = profil();
    let mut fork = depot("copie", 900, 900, "C", 10_000_000, 2020);
    fork.fork = true;
    let mut vieux = depot("vieux", 1, 0, "Python", 1000, 2019);
    vieux.archive = true;
    let depots = vec![depot("star", 50, 3, "Rust", 3000, 2025), depot("forke", 2, 9, "Rust", 1000, 2026), vieux, fork];
    let mut a25 = annee(2025, &[(d(2025, 3, 1), 5)]);
    a25.par_depot = vec![ContribDepot { nom: "moi/vieux".into(), proprio: "moi".into(), langage: Some("Python".into()), commits: 5, fork: false }];
    let mut a26 = annee(2026, &[(d(2026, 3, 1), 8)]);
    a26.par_depot = vec![
        ContribDepot { nom: "moi/forke".into(), proprio: "moi".into(), langage: Some("Rust".into()), commits: 7, fork: false },
        ContribDepot { nom: "autre/projet".into(), proprio: "autre".into(), langage: Some("Go".into()), commits: 1, fork: false },
    ];
    let a = [a25, a26];
    let dn = Donnees { profil: &p, annees: &a, depots: &depots, detail: None, aujourdhui: d(2026, 12, 11) };
    let t = tableau(&dn, Periode::Total);
    assert_eq!(t.langages.favori.as_deref(), Some("Rust"));
    assert_eq!(t.langages.repartition[0].0, "Rust");
    assert!((t.langages.repartition[0].1 - 80.0).abs() < 1e-9);
    assert_eq!(t.langages.nb, 3);
    assert_eq!(t.langages.decouverts, vec!["Go".to_string(), "Rust".to_string()]);
    assert_eq!(t.langages.par_annee.iter().find(|(a, _)| *a == 2025).unwrap().1[0].0, "Python");
    assert_eq!(t.depots.plus_etoile.as_ref().unwrap().nom_complet, "moi/star");
    assert_eq!(t.depots.plus_forke.as_ref().unwrap().nom_complet, "moi/forke");
    assert_eq!(t.depots.plus_actif, Some(("moi/forke".to_string(), 7)));
    assert_eq!(t.depots.archives, 1);
    assert_eq!(t.depots.premier.as_ref().unwrap().nom_complet, "moi/vieux");
    assert_eq!(t.depots.plus_contribue.as_ref().unwrap().nom_complet, "moi/star");
    assert_eq!(t.generales.etoiles, 53);
    assert_eq!(t.generales.forks, 12);
    assert_eq!(t.generales.depots_publics, 4);
    assert_eq!(t.generales.projets_externes, 1);
    let t26 = tableau(&dn, Periode::Annee(2026));
    assert_eq!(t26.langages.favori.as_deref(), Some("Rust"));
    assert_eq!(t26.depots.crees, 1);
}

#[test]
fn progression_et_comparaison() {
    let p = profil();
    let a = [annee(2024, &[]), annee(2025, &[(d(2025, 2, 1), 10), (d(2025, 11, 1), 10)]), annee(2026, &[(d(2026, 2, 1), 30)])];
    let dn = Donnees { profil: &p, annees: &a, depots: &[], detail: None, aujourdhui: d(2026, 6, 1) };
    let t = tableau(&dn, Periode::Total);
    let evo: Vec<_> = t.progression.evolution.clone();
    assert_eq!(evo, vec![(2024, None), (2025, None), (2026, Some(50.0))]);
    let c = comparer(&dn, 2025, 2026);
    assert_eq!((c.a.contributions, c.b.contributions), (20, 30));
    assert_eq!(c.progression_contributions, Some(50.0));
    // cette année à date (jusqu'au 1er juin) contre la même période l'an dernier
    assert_eq!(t.progression.a_date, Some((30, 10)));
}

#[test]
fn archetypes() {
    use devstats::stats::archetype::Archetype;
    let p = profil();
    let nuit: Vec<Commit> = (0..30).map(|i| Commit { depot: "moi/a".into(), date: Utc.with_ymd_and_hms(2026, 1, 5 + i % 20, 23, 0, 0).unwrap() }).collect();
    let det = Detail { commits: nuit, ..Detail::default() };
    let dn = Donnees { profil: &p, annees: &[], depots: &[], detail: Some(&det), aujourdhui: d(2026, 12, 31) };
    assert_eq!(tableau(&dn, Periode::Total).archetype, Archetype::OiseauDeNuit);
    let we = [annee(2026, &[(d(2026, 1, 3), 10), (d(2026, 1, 4), 10), (d(2026, 1, 5), 1)])];
    let dn = Donnees { profil: &p, annees: &we, depots: &[], detail: None, aujourdhui: d(2026, 12, 31) };
    assert_eq!(tableau(&dn, Periode::Total).archetype, Archetype::GuerrierDuWeekend);
    let longue: Vec<(NaiveDate, u32)> = (0..40).map(|i| (d(2026, 3, 1) + chrono::Duration::days(i), 1)).collect();
    let a = [annee(2026, &longue)];
    let dn = Donnees { annees: &a, ..dn };
    assert_eq!(tableau(&dn, Periode::Total).archetype, Archetype::Marathonien);
    let depots: Vec<Depot> = ["Rust", "Go", "C", "Python", "Java", "Ruby"].iter().map(|l| depot(l, 0, 0, l, 10, 2026)).collect();
    let dn = Donnees { profil: &p, annees: &[], depots: &depots, detail: None, aujourdhui: d(2026, 12, 31) };
    assert_eq!(tableau(&dn, Periode::Total).archetype, Archetype::Polyglotte);
    let dn = Donnees { depots: &[], ..dn };
    assert_eq!(tableau(&dn, Periode::Total).archetype, Archetype::Explorateur);
    for a in Archetype::TOUS {
        assert!(!a.titre().is_empty() && !a.phrase().is_empty());
    }
}
