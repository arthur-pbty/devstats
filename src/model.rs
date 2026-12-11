//! Données d'un profil GitHub, telles que stockées.

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum EtatCollecte {
    Jamais,
    EnFile,
    /// Phase rapide en cours (identité, calendriers, dépôts).
    Rapide,
    /// Phase détaillée : `faits` dépôts sur `total`.
    Detail { faits: u32, total: u32 },
    /// Quota GitHub presque épuisé : reprise à cette date.
    Pause { reprise: DateTime<Utc> },
    Pret,
    Echec(String),
    Introuvable,
    Organisation,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Profil {
    pub login: String,
    /// Identifiant GraphQL (pour filtrer les commits par auteur).
    #[serde(default)]
    pub id: Option<String>,
    pub nom: Option<String>,
    pub avatar: Option<String>,
    pub cree_le: Option<DateTime<Utc>>,
    /// Années où le compte a des contributions (`contributionYears`), triées.
    pub annees: Vec<i32>,
    pub maj_le: Option<DateTime<Utc>>,
    pub etat: EtatCollecte,
    /// Plafonds atteints (dépôts, commits) : signalés sur la page.
    #[serde(default)]
    pub tronque: bool,
}

impl Profil {
    pub fn nouveau(login: &str) -> Self {
        Profil { login: login.to_string(), id: None, nom: None, avatar: None, cree_le: None, annees: vec![], maj_le: None, etat: EtatCollecte::Jamais, tronque: false }
    }

    /// Nom affiché : le nom s'il existe, sinon le pseudo.
    pub fn affiche(&self) -> &str {
        self.nom.as_deref().filter(|n| !n.trim().is_empty()).unwrap_or(&self.login)
    }
}

/// Commits d'un utilisateur dans un dépôt pendant une année.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct ContribDepot {
    pub nom: String,
    pub proprio: String,
    pub langage: Option<String>,
    pub commits: u32,
    pub fork: bool,
}

/// Une année du calendrier de contributions et ses totaux.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Annee {
    pub annee: i32,
    pub jours: Vec<(NaiveDate, u32)>,
    pub commits: u32,
    pub prs: u32,
    pub issues: u32,
    pub revues: u32,
    pub privees: u32,
    pub par_depot: Vec<ContribDepot>,
    /// Dépôts où une PR a été ouverte cette année (nom complet, propriétaire).
    #[serde(default)]
    pub depots_prs: Vec<(String, String)>,
}

impl Annee {
    pub fn vide(annee: i32) -> Self {
        Annee { annee, jours: vec![], commits: 0, prs: 0, issues: 0, revues: 0, privees: 0, par_depot: vec![], depots_prs: vec![] }
    }

    pub fn contributions(&self) -> u32 {
        self.jours.iter().map(|(_, n)| n).sum()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Depot {
    pub nom_complet: String,
    pub proprio: String,
    pub description: Option<String>,
    pub fork: bool,
    pub archive: bool,
    pub etoiles: u32,
    pub forks: u32,
    pub cree_le: DateTime<Utc>,
    pub pousse_le: Option<DateTime<Utc>>,
    pub langage: Option<String>,
    pub langages: Vec<(String, u64)>,
    /// Commits de la branche par défaut, tous auteurs.
    pub commits_total: u32,
}

impl Depot {
    pub fn vide() -> Self {
        Depot { nom_complet: String::new(), proprio: String::new(), description: None, fork: false, archive: false, etoiles: 0, forks: 0, cree_le: DateTime::UNIX_EPOCH, pousse_le: None, langage: None, langages: vec![], commits_total: 0 }
    }

    /// Nom sans le propriétaire.
    pub fn nom(&self) -> &str {
        self.nom_complet.split('/').nth(1).unwrap_or(&self.nom_complet)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Commit {
    pub depot: String,
    pub date: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Collab {
    pub login: String,
    /// Dépôts en commun.
    pub depots: u32,
    /// Commits de ce collaborateur dans ces dépôts.
    pub commits: u32,
}

/// Données de la phase détaillée.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Detail {
    pub commits: Vec<Commit>,
    pub collabs: Vec<Collab>,
    /// Contributeurs distincts (hors lui-même et bots) des dépôts où il a commité.
    pub nb_collab: u32,
    pub prs_externes: u32,
    pub depots_prs_externes: Vec<String>,
    pub prs_ouvertes: u32,
    pub prs_fusionnees: u32,
    pub issues: u32,
    pub contribue_a: u32,
}
