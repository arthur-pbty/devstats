//! Statistiques calculées à la volée à partir des données stockées.

pub mod archetype;
pub mod calendrier;

use crate::model::{Annee, Collab, Depot, Detail, Profil};
use archetype::{Archetype, Indices};
use chrono::{Datelike, NaiveDate, Weekday};
use std::collections::{BTreeMap, HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Periode {
    Total,
    Annee(i32),
}

impl Periode {
    pub fn contient(self, annee: i32) -> bool {
        match self {
            Periode::Total => true,
            Periode::Annee(a) => a == annee,
        }
    }
}

pub struct Donnees<'a> {
    pub profil: &'a Profil,
    pub annees: &'a [Annee],
    pub depots: &'a [Depot],
    pub detail: Option<&'a Detail>,
    pub aujourdhui: NaiveDate,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Generales {
    pub contributions: u32,
    pub commits: u32,
    pub prs: u32,
    pub issues: u32,
    pub revues: u32,
    pub privees: u32,
    pub depots_publics: u32,
    /// Dépôts où il a commité ou ouvert une PR sur la période.
    pub contribue_a: u32,
    pub projets_externes: u32,
    pub etoiles: u32,
    pub forks: u32,
    pub jours_actifs: u32,
    pub serie: u32,
    pub serie_bornes: Option<(NaiveDate, NaiveDate)>,
    pub moyenne_jour: f64,
    pub annee_record: Option<(i32, u32)>,
    /// Totaux « depuis toujours » de GitHub (phase détaillée).
    pub prs_ouvertes: Option<u32>,
    pub prs_fusionnees: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Habitudes {
    /// Lundi = 0.
    pub par_jour: [u32; 7],
    pub jour_favori: Option<Weekday>,
    /// Commits datés par heure de Paris (vide si inconnu).
    pub heures: Option<[u32; 24]>,
    pub heure_favorite: Option<u32>,
    pub commits_dates: u32,
    /// Janvier = 0, toutes années de la période cumulées.
    pub par_mois: [u32; 12],
    /// (année, mois 1–12, contributions).
    pub mois_record: Option<(i32, u32, u32)>,
    /// (contributions le week-end, % du total).
    pub weekend: (u32, f64),
    pub plus_grosse_journee: Option<(NaiveDate, u32)>,
    /// Jours de la période (pour la carte de chaleur et les graphiques).
    pub jours: Vec<(NaiveDate, u32)>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Langages {
    /// (langage, % des octets) des dépôts possédés non forkés, décroissant.
    pub repartition: Vec<(String, f64)>,
    pub favori: Option<String>,
    pub nb: u32,
    /// Par année : (langage, commits) décroissant.
    pub par_annee: Vec<(i32, Vec<(String, u32)>)>,
    pub decouverts: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Depots {
    /// Dépôts possédés, triés par étoiles puis date de mise à jour.
    pub liste: Vec<Depot>,
    pub plus_etoile: Option<Depot>,
    pub plus_forke: Option<Depot>,
    /// (dépôt, commits de l'utilisateur sur la période).
    pub plus_actif: Option<(String, u32)>,
    pub plus_contribue: Option<Depot>,
    pub archives: u32,
    pub forks_possedes: u32,
    pub par_langage: Vec<(String, u32)>,
    pub premier: Option<Depot>,
    /// Dépôts créés sur la période (hors forks).
    pub crees: u32,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Collaborations {
    /// ≈ contributeurs distincts des dépôts où il a commité (depuis toujours).
    pub nb: u32,
    pub frequent: Option<Collab>,
    pub prs_externes: u32,
    pub depots_prs_externes: Vec<String>,
    pub projets_externes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct LigneAnnee {
    pub annee: i32,
    pub contributions: u32,
    pub commits: u32,
    pub prs: u32,
    pub issues: u32,
    pub jours_actifs: u32,
    pub serie: u32,
    pub plus_grosse_journee: u32,
    pub depots_crees: u32,
    pub langage: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Progression {
    pub annees: Vec<LigneAnnee>,
    /// % de contributions par rapport à l'année d'avant (None si l'année d'avant est à 0).
    pub evolution: Vec<(i32, Option<f64>)>,
    /// Dépôts possédés existants à la fin de chaque année (cumul).
    pub depots_cumules: Vec<(i32, u32)>,
    /// (cette année jusqu'à aujourd'hui, même période l'an dernier).
    pub a_date: Option<(u32, u32)>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Tableau {
    pub periode: Periode,
    pub generales: Generales,
    pub habitudes: Habitudes,
    pub langages: Langages,
    pub depots: Depots,
    pub collab: Option<Collaborations>,
    pub progression: Progression,
    pub archetype: Archetype,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Comparaison {
    pub a: LigneAnnee,
    pub b: LigneAnnee,
    pub progression_contributions: Option<f64>,
}

fn pct(nouveau: u32, ancien: u32) -> Option<f64> {
    (ancien > 0).then(|| (nouveau as f64 - ancien as f64) / ancien as f64 * 100.0)
}

fn est_externe(proprio: &str, login: &str) -> bool {
    !proprio.eq_ignore_ascii_case(login)
}

fn jours_periode(d: &Donnees, p: Periode) -> Vec<(NaiveDate, u32)> {
    let mut v: Vec<(NaiveDate, u32)> = d.annees.iter().filter(|a| p.contient(a.annee)).flat_map(|a| a.jours.iter().copied()).filter(|(j, _)| *j <= d.aujourdhui).collect();
    v.sort();
    v
}

fn commits_periode<'a>(d: &'a Donnees, p: Periode) -> Vec<&'a crate::model::Commit> {
    d.detail.map(|x| x.commits.iter().filter(|c| p.contient(calendrier::annee_paris(c.date))).collect()).unwrap_or_default()
}

/// Commits de l'utilisateur par langage sur la période (d'après le langage principal de chaque dépôt).
fn langages_commits(d: &Donnees, p: Periode) -> Vec<(String, u32)> {
    let mut m: HashMap<String, u32> = HashMap::new();
    for a in d.annees.iter().filter(|a| p.contient(a.annee)) {
        for c in &a.par_depot {
            if let Some(l) = &c.langage {
                *m.entry(l.clone()).or_default() += c.commits;
            }
        }
    }
    trier(m)
}

fn trier(m: HashMap<String, u32>) -> Vec<(String, u32)> {
    let mut v: Vec<_> = m.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    v
}

fn ligne_annee(d: &Donnees, a: &Annee) -> LigneAnnee {
    let jours: Vec<_> = a.jours.iter().copied().filter(|(j, _)| *j <= d.aujourdhui).collect();
    LigneAnnee {
        annee: a.annee,
        contributions: jours.iter().map(|j| j.1).sum(),
        commits: a.commits,
        prs: a.prs,
        issues: a.issues,
        jours_actifs: jours.iter().filter(|j| j.1 > 0).count() as u32,
        serie: calendrier::serie_max(&jours).0,
        plus_grosse_journee: jours.iter().map(|j| j.1).max().unwrap_or(0),
        depots_crees: d.depots.iter().filter(|x| !x.fork && x.cree_le.year() == a.annee).count() as u32,
        langage: langages_commits(d, Periode::Annee(a.annee)).into_iter().next().map(|x| x.0),
    }
}

pub fn tableau(d: &Donnees, p: Periode) -> Tableau {
    let login = &d.profil.login;
    let jours = jours_periode(d, p);
    let annees: Vec<&Annee> = d.annees.iter().filter(|a| p.contient(a.annee)).collect();
    let possedes: Vec<&Depot> = d.depots.iter().filter(|x| !x.fork).collect();

    // — Générales
    let contributions: u32 = jours.iter().map(|j| j.1).sum();
    let (serie, serie_bornes) = calendrier::serie_max(&jours);
    let premier_actif = jours.iter().find(|j| j.1 > 0).map(|j| j.0);
    let fin = match p {
        Periode::Total => d.aujourdhui,
        Periode::Annee(a) => NaiveDate::from_ymd_opt(a, 12, 31).unwrap_or(d.aujourdhui).min(d.aujourdhui),
    };
    let debut = match p {
        Periode::Total => premier_actif,
        Periode::Annee(a) => NaiveDate::from_ymd_opt(a, 1, 1),
    };
    let moyenne_jour = match debut {
        Some(db) if fin >= db && contributions > 0 => contributions as f64 / ((fin - db).num_days() + 1) as f64,
        _ => 0.0,
    };
    let mut touches: HashSet<String> = HashSet::new();
    let mut externes: HashSet<String> = HashSet::new();
    for a in &annees {
        for c in &a.par_depot {
            touches.insert(c.nom.to_lowercase());
            if est_externe(&c.proprio, login) {
                externes.insert(c.nom.clone());
            }
        }
        for (nom, proprio) in &a.depots_prs {
            touches.insert(nom.to_lowercase());
            if est_externe(proprio, login) {
                externes.insert(nom.clone());
            }
        }
    }
    let lignes: Vec<LigneAnnee> = d.annees.iter().map(|a| ligne_annee(d, a)).collect();
    let annee_record = lignes.iter().filter(|l| p.contient(l.annee) && l.contributions > 0).max_by(|a, b| a.contributions.cmp(&b.contributions).then(b.annee.cmp(&a.annee))).map(|l| (l.annee, l.contributions));
    let total = p == Periode::Total;
    let generales = Generales {
        contributions,
        commits: annees.iter().map(|a| a.commits).sum(),
        prs: annees.iter().map(|a| a.prs).sum(),
        issues: annees.iter().map(|a| a.issues).sum(),
        revues: annees.iter().map(|a| a.revues).sum(),
        privees: annees.iter().map(|a| a.privees).sum(),
        depots_publics: d.depots.len() as u32,
        contribue_a: touches.len() as u32,
        projets_externes: externes.len() as u32,
        etoiles: possedes.iter().map(|x| x.etoiles).sum(),
        forks: possedes.iter().map(|x| x.forks).sum(),
        jours_actifs: jours.iter().filter(|j| j.1 > 0).count() as u32,
        serie,
        serie_bornes,
        moyenne_jour,
        annee_record,
        prs_ouvertes: d.detail.filter(|_| total).map(|x| x.prs_ouvertes),
        prs_fusionnees: d.detail.filter(|_| total).map(|x| x.prs_fusionnees),
    };

    // — Habitudes
    let mut par_jour = [0u32; 7];
    let mut par_mois = [0u32; 12];
    let mut mois: BTreeMap<(i32, u32), u32> = BTreeMap::new();
    for (j, n) in &jours {
        par_jour[j.weekday().num_days_from_monday() as usize] += n;
        par_mois[j.month0() as usize] += n;
        *mois.entry((j.year(), j.month())).or_default() += n;
    }
    let favori = |t: &[u32]| t.iter().enumerate().filter(|(_, n)| **n > 0).max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(&a.0))).map(|(i, _)| i);
    let jour_favori = favori(&par_jour).and_then(|i| Weekday::try_from(i as u8).ok());
    let commits = commits_periode(d, p);
    let heures = d.detail.map(|_| {
        let mut h = [0u32; 24];
        for c in &commits {
            h[calendrier::heure_paris(c.date).1 as usize] += 1;
        }
        h
    });
    let commits_dates = commits.len() as u32;
    let heure_favorite = heures.filter(|_| commits_dates >= 20).and_then(|h| favori(&h)).map(|i| i as u32);
    let weekend_n = par_jour[5] + par_jour[6];
    let habitudes = Habitudes {
        par_jour,
        jour_favori,
        heures,
        heure_favorite,
        commits_dates,
        par_mois,
        mois_record: mois.iter().filter(|(_, n)| **n > 0).max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(a.0))).map(|((a, m), n)| (*a, *m, *n)),
        weekend: (weekend_n, if contributions > 0 { weekend_n as f64 / contributions as f64 * 100.0 } else { 0.0 }),
        plus_grosse_journee: jours.iter().filter(|j| j.1 > 0).max_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(&a.0))).copied(),
        jours,
    };

    // — Langages
    let mut octets: HashMap<String, u64> = HashMap::new();
    for x in &possedes {
        for (l, n) in &x.langages {
            *octets.entry(l.clone()).or_default() += n;
        }
    }
    let somme: u64 = octets.values().sum();
    let mut repartition: Vec<(String, f64)> = octets.iter().map(|(l, n)| (l.clone(), if somme > 0 { *n as f64 / somme as f64 * 100.0 } else { 0.0 })).collect();
    repartition.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    let par_annee: Vec<(i32, Vec<(String, u32)>)> = d.annees.iter().map(|a| (a.annee, langages_commits(d, Periode::Annee(a.annee)))).collect();
    let mut premiere: HashMap<String, i32> = HashMap::new();
    for (a, ls) in &par_annee {
        for (l, _) in ls {
            premiere.entry(l.clone()).or_insert(*a);
        }
    }
    let debut_activite = par_annee.iter().find(|(_, l)| !l.is_empty()).map(|(a, _)| *a);
    let reference = match p {
        Periode::Total => d.aujourdhui.year(),
        Periode::Annee(a) => a,
    };
    let mut decouverts: Vec<String> = premiere.iter().filter(|(_, a)| (**a == reference || **a == reference - 1) && Some(**a) != debut_activite).map(|(l, _)| l.clone()).collect();
    decouverts.sort();
    let mut tous: HashSet<String> = octets.keys().cloned().collect();
    for (_, ls) in par_annee.iter().filter(|(a, _)| p.contient(*a)) {
        tous.extend(ls.iter().map(|x| x.0.clone()));
    }
    let favori_langage = match p {
        Periode::Total => repartition.first().map(|x| x.0.clone()).or_else(|| langages_commits(d, p).into_iter().next().map(|x| x.0)),
        Periode::Annee(_) => langages_commits(d, p).into_iter().next().map(|x| x.0),
    };
    let langages = Langages { repartition, favori: favori_langage, nb: tous.len() as u32, par_annee, decouverts };

    // — Dépôts
    let mut liste = d.depots.to_vec();
    liste.sort_by(|a, b| b.etoiles.cmp(&a.etoiles).then(b.pousse_le.cmp(&a.pousse_le)).then(a.nom_complet.cmp(&b.nom_complet)));
    let max_par = |f: fn(&Depot) -> u32| possedes.iter().filter(|x| f(x) > 0).max_by(|a, b| f(a).cmp(&f(b)).then(b.cree_le.cmp(&a.cree_le))).map(|x| (*x).clone());
    let mut actifs: HashMap<String, u32> = HashMap::new();
    for a in &annees {
        for c in &a.par_depot {
            *actifs.entry(c.nom.clone()).or_default() += c.commits;
        }
    }
    let mut par_langage: HashMap<String, u32> = HashMap::new();
    for x in &possedes {
        *par_langage.entry(x.langage.clone().unwrap_or_else(|| (crate::langue::t("Autre", "Other")).into())).or_default() += 1;
    }
    let depots = Depots {
        plus_etoile: max_par(|x| x.etoiles),
        plus_forke: max_par(|x| x.forks),
        plus_contribue: max_par(|x| x.commits_total),
        plus_actif: trier(actifs).into_iter().next().filter(|x| x.1 > 0),
        archives: d.depots.iter().filter(|x| x.archive).count() as u32,
        forks_possedes: d.depots.iter().filter(|x| x.fork).count() as u32,
        par_langage: trier(par_langage),
        premier: possedes.iter().min_by_key(|x| x.cree_le).map(|x| (*x).clone()),
        crees: possedes.iter().filter(|x| p.contient(x.cree_le.year())).count() as u32,
        liste,
    };

    // — Collaborations
    let collab = d.detail.map(|x| {
        let mut projets: Vec<String> = externes.iter().cloned().collect();
        projets.sort();
        Collaborations { nb: x.nb_collab, frequent: x.collabs.first().cloned(), prs_externes: x.prs_externes, depots_prs_externes: x.depots_prs_externes.clone(), projets_externes: projets }
    });

    // — Progression
    let evolution = lignes.iter().enumerate().map(|(i, l)| (l.annee, if i == 0 { None } else { pct(l.contributions, lignes[i - 1].contributions) })).collect();
    let mut depots_cumules = vec![];
    for l in &lignes {
        depots_cumules.push((l.annee, possedes.iter().filter(|x| x.cree_le.year() <= l.annee).count() as u32));
    }
    let a_date = {
        let auj = d.aujourdhui;
        let somme_jusqua = |annee: i32| -> Option<u32> {
            let a = d.annees.iter().find(|a| a.annee == annee)?;
            let limite = NaiveDate::from_ymd_opt(annee, auj.month(), auj.day()).or_else(|| NaiveDate::from_ymd_opt(annee, auj.month(), auj.day() - 1))?;
            Some(a.jours.iter().filter(|(j, _)| *j <= limite).map(|j| j.1).sum())
        };
        match (somme_jusqua(auj.year()), somme_jusqua(auj.year() - 1)) {
            (Some(c), Some(pr)) => Some((c, pr)),
            _ => None,
        }
    };
    let progression = Progression { annees: lignes, evolution, depots_cumules, a_date };

    let nuit = commits.iter().filter(|c| {
        let h = calendrier::heure_paris(c.date).1;
        !(5..22).contains(&h)
    });
    let matin = commits.iter().filter(|c| (5..9).contains(&calendrier::heure_paris(c.date).1));
    let archetype = Archetype::de(&Indices {
        commits_dates,
        commits_nuit: nuit.count() as u32,
        commits_matin: matin.count() as u32,
        contributions,
        weekend: weekend_n,
        serie,
        langages: langages.nb,
        etoiles: generales.etoiles,
        depots_crees: depots.crees,
        projets_externes: generales.projets_externes,
        jours_actifs: generales.jours_actifs,
    });

    Tableau { periode: p, generales, habitudes, langages, depots, collab, progression, archetype }
}

/// Comparaison de deux années.
pub fn comparer(d: &Donnees, a: i32, b: i32) -> Comparaison {
    let ligne = |x: i32| d.annees.iter().find(|y| y.annee == x).map(|y| ligne_annee(d, y)).unwrap_or(LigneAnnee { annee: x, ..Default::default() });
    let (la, lb) = (ligne(a), ligne(b));
    let progression_contributions = pct(lb.contributions, la.contributions);
    Comparaison { a: la, b: lb, progression_contributions }
}
