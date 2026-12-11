//! File de collecte : une seule tâche traite les profils un par un, poliment, et remplit la base.
//! Phase rapide (identité, calendriers, dépôts) puis phase détaillée (totaux, heures des commits,
//! collaborateurs, PR externes). Le quota GitHub est surveillé : sous 10 %, pause jusqu'à sa remise à zéro.

use crate::db::Db;
use crate::github::{self, Q_ANNEE, Q_DEPOTS, Q_TOTAUX, Q_USER};
use crate::http::{ErreurGh, Fetch};
use crate::model::{Collab, Commit, EtatCollecte, Detail, Profil};
use anyhow::Result;
use chrono::{DateTime, Datelike, Utc};
use serde_json::{json, Value};
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::Notify;

pub const FILE_MAX: usize = 50;
/// Délai minimal entre deux mises à jour demandées à la main.
pub const DELAI_MAJ_FORCEE_H: i64 = 1;
/// Au-delà, une visite relance la mise à jour d'elle-même.
pub const FRAICHEUR_H: i64 = 24;
pub const DEPOTS_MAX: usize = 300;
/// Dépôts examinés pour les heures et les collaborateurs.
pub const DEPOTS_DETAIL_MAX: usize = 100;
pub const COMMITS_PAR_DEPOT_MAX: usize = 300;
pub const COMMITS_MAX: usize = 3000;
const LOT_HISTOIRES: usize = 10;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Refus {
    FilePleine,
    TropRecent,
}

/// Place dans la file (0 = en cours de traitement).
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct Position(pub u32);

#[derive(Debug, Clone, Default)]
pub struct Sante {
    pub derniere_ok: Option<DateTime<Utc>>,
    pub jeton_refuse: bool,
}

struct Inner {
    db: Db,
    gh: Arc<dyn Fetch>,
    file: Mutex<VecDeque<String>>,
    en_cours: Mutex<Option<String>>,
    reveil: Notify,
    sante: Mutex<Sante>,
}

#[derive(Clone)]
pub struct FileCollecte(Arc<Inner>);

impl FileCollecte {
    /// File sans tâche de traitement (tests).
    pub fn en_attente(db: Db, gh: Arc<dyn Fetch>) -> Self {
        FileCollecte(Arc::new(Inner { db, gh, file: Mutex::new(VecDeque::new()), en_cours: Mutex::new(None), reveil: Notify::new(), sante: Mutex::new(Sante::default()) }))
    }

    pub fn demarrer(db: Db, gh: Arc<dyn Fetch>) -> Self {
        let f = Self::en_attente(db, gh);
        for l in f.0.db.profils_en_cours() {
            let _ = f.demander(&l, false);
        }
        let g = f.clone();
        tokio::spawn(async move { g.boucle().await });
        f
    }

    pub fn position(&self, login: &str) -> Option<u32> {
        if self.0.en_cours.lock().unwrap().as_deref() == Some(login) {
            return Some(0);
        }
        self.0.file.lock().unwrap().iter().position(|l| l == login).map(|i| i as u32 + 1)
    }

    pub fn sante(&self) -> Sante {
        self.0.sante.lock().unwrap().clone()
    }

    pub fn demander(&self, login: &str, force: bool) -> Result<Position, Refus> {
        let existant = self.0.db.profil(login);
        if force {
            if let Some(m) = existant.as_ref().and_then(|p| p.maj_le) {
                if Utc::now() - m < chrono::Duration::hours(DELAI_MAJ_FORCEE_H) {
                    return Err(Refus::TropRecent);
                }
            }
        }
        if let Some(p) = self.position(login) {
            return Ok(Position(p));
        }
        let pos = {
            let mut f = self.0.file.lock().unwrap();
            if f.len() >= FILE_MAX {
                return Err(Refus::FilePleine);
            }
            f.push_back(login.to_string());
            f.len() as u32
        };
        let mut p = existant.unwrap_or_else(|| Profil::nouveau(login));
        p.etat = EtatCollecte::EnFile;
        self.0.db.ecrire_profil(&p);
        self.0.reveil.notify_one();
        Ok(Position(pos))
    }

    async fn boucle(self) {
        loop {
            let suivant = self.0.file.lock().unwrap().pop_front();
            let Some(login) = suivant else {
                self.0.reveil.notified().await;
                continue;
            };
            *self.0.en_cours.lock().unwrap() = Some(login.clone());
            let r = self.collecter(&login).await;
            *self.0.en_cours.lock().unwrap() = None;
            if let Err(e) = r {
                eprintln!("collecte {login} : {e:#}");
                if matches!(e.downcast_ref::<ErreurGh>(), Some(ErreurGh::Jeton)) {
                    self.0.sante.lock().unwrap().jeton_refuse = true;
                }
                if let Some(mut p) = self.0.db.profil(&login) {
                    p.etat = EtatCollecte::Echec(format!("{e:#}"));
                    self.0.db.ecrire_profil(&p);
                }
                let f = self.clone();
                tokio::spawn(async move {
                    tokio::time::sleep(Duration::from_secs(3600)).await;
                    if matches!(f.0.db.profil(&login).map(|p| p.etat), Some(EtatCollecte::Echec(_))) {
                        let _ = f.demander(&login, false);
                    }
                });
            }
        }
    }

    fn etat(&self, p: &mut Profil, etat: EtatCollecte) {
        p.etat = etat;
        self.0.db.ecrire_profil(p);
    }

    /// Attend la remise à zéro du quota, en l'affichant sur le profil, puis revient à l'état d'avant.
    async fn pause(&self, p: &mut Profil, reprise: DateTime<Utc>) {
        let avant = p.etat.clone();
        self.etat(p, EtatCollecte::Pause { reprise });
        let attente = (reprise - Utc::now()).to_std().unwrap_or_default() + Duration::from_secs(1);
        tokio::time::sleep(attente).await;
        self.etat(p, avant);
    }

    fn ok(&self) {
        let mut s = self.0.sante.lock().unwrap();
        s.derniere_ok = Some(Utc::now());
        s.jeton_refuse = false;
    }

    async fn gql(&self, p: &mut Profil, q: &str, vars: Value) -> Result<Value> {
        loop {
            match self.0.gh.graphql(q, vars.clone()).await {
                Ok(v) => {
                    if let Err(e) = github::donnees(&v) {
                        if let Some(ErreurGh::Quota { reprise }) = e.downcast_ref::<ErreurGh>() {
                            self.pause(p, *reprise).await;
                            continue;
                        }
                    }
                    self.ok();
                    if let Some((reste, limite, reprise)) = github::parse_quota(&v) {
                        if (reste as u64) * 10 < limite as u64 {
                            self.pause(p, reprise).await;
                        }
                    }
                    return Ok(v);
                }
                Err(e) => match e.downcast_ref::<ErreurGh>() {
                    Some(ErreurGh::Quota { reprise }) => self.pause(p, *reprise).await,
                    _ => return Err(e),
                },
            }
        }
    }

    async fn rest(&self, p: &mut Profil, chemin: &str) -> Result<Option<Value>> {
        loop {
            match self.0.gh.rest(chemin).await {
                Ok(v) => {
                    self.ok();
                    return Ok(v);
                }
                Err(e) => match e.downcast_ref::<ErreurGh>() {
                    Some(ErreurGh::Quota { reprise }) => self.pause(p, *reprise).await,
                    _ => return Err(e),
                },
            }
        }
    }

    async fn collecter(&self, login: &str) -> Result<()> {
        let db = &self.0.db;
        let ancien = db.profil(login);
        let deja_collecte = ancien.as_ref().and_then(|a| a.maj_le).is_some();
        let mut p = ancien.unwrap_or_else(|| Profil::nouveau(login));
        self.etat(&mut p, EtatCollecte::Rapide);

        // 1. Rapide : identité.
        let v = self.gql(&mut p, Q_USER, json!({ "login": login })).await?;
        let Some(u) = github::parse_user(&v)? else {
            p.maj_le = Some(Utc::now());
            self.etat(&mut p, EtatCollecte::Introuvable);
            return Ok(());
        };
        if u.typ != "User" {
            p.maj_le = Some(Utc::now());
            self.etat(&mut p, EtatCollecte::Organisation);
            return Ok(());
        }
        p.id = u.id;
        p.nom = u.nom;
        p.avatar = u.avatar;
        p.cree_le = u.cree_le;
        p.annees = u.annees;
        self.etat(&mut p, EtatCollecte::Rapide);

        // Calendriers : les années closes déjà connues ne changent plus.
        let courante = Utc::now().year();
        let connues: Vec<i32> = db.annees(login).iter().map(|a| a.annee).collect();
        for annee in p.annees.clone() {
            if deja_collecte && annee < courante - 1 && connues.contains(&annee) {
                continue;
            }
            let vars = json!({ "login": login, "from": format!("{annee}-01-01T00:00:00Z"), "to": format!("{annee}-12-31T23:59:59Z") });
            let v = self.gql(&mut p, Q_ANNEE, vars).await?;
            db.ecrire_annee(login, &github::parse_annee(&v, annee)?);
        }

        // Dépôts possédés, les plus récemment poussés d'abord, plafonnés.
        let mut depots = vec![];
        let mut apres: Option<String> = None;
        p.tronque = false;
        loop {
            let v = self.gql(&mut p, Q_DEPOTS, json!({ "login": login, "apres": apres })).await?;
            let (page, suite) = github::parse_depots(&v)?;
            depots.extend(page);
            if depots.len() >= DEPOTS_MAX {
                p.tronque = suite.is_some() || depots.len() > DEPOTS_MAX;
                depots.truncate(DEPOTS_MAX);
                break;
            }
            match suite {
                Some(s) => apres = Some(s),
                None => break,
            }
        }
        db.ecrire_depots(login, &depots);

        // 2. Détail.
        let annees = db.annees(login);
        let mut commits_par_depot: HashMap<String, u32> = HashMap::new();
        for a in &annees {
            for c in &a.par_depot {
                *commits_par_depot.entry(c.nom.clone()).or_default() += c.commits;
            }
        }
        let mut cibles: Vec<(String, u32)> = commits_par_depot.into_iter().collect();
        cibles.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        cibles.truncate(DEPOTS_DETAIL_MAX);
        let cibles: Vec<(String, String)> = cibles.into_iter().filter_map(|(n, _)| n.split_once('/').map(|(o, r)| (o.to_string(), r.to_string()))).collect();
        let lots: Vec<_> = cibles.chunks(LOT_HISTOIRES).collect();
        let total = (2 + lots.len() + cibles.len()) as u32;
        let mut faits = 0u32;
        let mut avance = |s: &Self, p: &mut Profil| {
            s.etat(p, EtatCollecte::Detail { faits, total });
            faits += 1;
        };

        avance(self, &mut p);
        let t = github::parse_totaux(&self.gql(&mut p, Q_TOTAUX, json!({ "login": login })).await?)?;
        let mut detail = Detail { prs_ouvertes: t.prs_ouvertes, prs_fusionnees: t.prs_fusionnees, issues: t.issues, contribue_a: t.contribue_a, ..Detail::default() };

        // Heures : commits de l'utilisateur dans ses dépôts les plus actifs.
        if let Some(id) = p.id.clone() {
            for lot in &lots {
                avance(self, &mut p);
                let mut reste: Vec<(String, String, Option<String>)> = lot.iter().map(|(o, r)| (o.clone(), r.clone(), None)).collect();
                let mut vus: HashMap<String, usize> = HashMap::new();
                while !reste.is_empty() && detail.commits.len() < COMMITS_MAX {
                    let v = self.gql(&mut p, &github::requete_histoires(&reste), json!({ "id": id })).await?;
                    let mut suivants = vec![];
                    for ((o, r, _), (nom, dates, suite)) in reste.iter().zip(github::parse_histoires(&v)?) {
                        if nom.is_empty() {
                            continue;
                        }
                        let n = vus.entry(nom.clone()).or_default();
                        for d in dates {
                            if *n >= COMMITS_PAR_DEPOT_MAX || detail.commits.len() >= COMMITS_MAX {
                                break;
                            }
                            detail.commits.push(Commit { depot: nom.clone(), date: d });
                            *n += 1;
                        }
                        if let Some(s) = suite.filter(|_| *n < COMMITS_PAR_DEPOT_MAX) {
                            suivants.push((o.clone(), r.clone(), Some(s)));
                        }
                    }
                    reste = suivants;
                }
            }
        }

        // Collaborateurs : contributeurs humains des mêmes dépôts.
        let moi = login.to_lowercase();
        let mut collabs: HashMap<String, Collab> = HashMap::new();
        for (o, r) in &cibles {
            avance(self, &mut p);
            let Some(v) = self.rest(&mut p, &format!("/repos/{o}/{r}/contributors?per_page=100")).await? else { continue };
            for (l, n) in github::parse_contributeurs(&v) {
                if l == moi {
                    continue;
                }
                let c = collabs.entry(l.clone()).or_insert(Collab { login: l, depots: 0, commits: 0 });
                c.depots += 1;
                c.commits += n;
            }
        }
        detail.nb_collab = collabs.len() as u32;
        let mut collabs: Vec<Collab> = collabs.into_values().collect();
        collabs.sort_by(|a, b| b.depots.cmp(&a.depots).then(b.commits.cmp(&a.commits)).then(a.login.cmp(&b.login)));
        collabs.truncate(20);
        detail.collabs = collabs;

        // PR fusionnées dans les dépôts des autres.
        avance(self, &mut p);
        if let Some(v) = self.rest(&mut p, &format!("/search/issues?q=author:{login}+type:pr+is:merged+-user:{login}&per_page=100")).await? {
            let (n, d) = github::parse_recherche_prs(&v);
            detail.prs_externes = n;
            detail.depots_prs_externes = d;
        }
        db.ecrire_detail(login, &detail);

        p.maj_le = Some(Utc::now());
        self.etat(&mut p, EtatCollecte::Pret);
        Ok(())
    }
}
