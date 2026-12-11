//! Base SQLite : profils, années, dépôts et détails, en JSON.

use crate::model::{Annee, Depot, Detail, EtatCollecte, Profil};
use anyhow::{Context, Result};
use rusqlite::{params, Connection, OptionalExtension};
use std::path::Path;
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct Db(Arc<Mutex<Connection>>);

const SCHEMA: &str = "
PRAGMA journal_mode=WAL;
CREATE TABLE IF NOT EXISTS profil (login TEXT PRIMARY KEY, json TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS annee (login TEXT NOT NULL, annee INTEGER NOT NULL, json TEXT NOT NULL, PRIMARY KEY (login, annee));
CREATE TABLE IF NOT EXISTS depots (login TEXT PRIMARY KEY, json TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS detail (login TEXT PRIMARY KEY, json TEXT NOT NULL);
";

impl Db {
    pub fn ouvrir(chemin: &Path) -> Result<Db> {
        let c = Connection::open(chemin).with_context(|| format!("ouverture de {}", chemin.display()))?;
        c.execute_batch(SCHEMA).context("schéma")?;
        Ok(Db(Arc::new(Mutex::new(c))))
    }

    pub fn memoire() -> Db {
        let c = Connection::open_in_memory().expect("sqlite en mémoire");
        c.execute_batch(SCHEMA).expect("schéma");
        Db(Arc::new(Mutex::new(c)))
    }

    fn c(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn ping(&self) -> bool {
        self.c().query_row("SELECT 1", [], |r| r.get::<_, i64>(0)).is_ok()
    }

    fn lire<T: serde::de::DeserializeOwned>(&self, table: &str, login: &str) -> Option<T> {
        let j: Option<String> = self.c().query_row(&format!("SELECT json FROM {table} WHERE login = ?1"), [login], |r| r.get(0)).optional().ok()?;
        serde_json::from_str(&j?).ok()
    }

    fn ecrire<T: serde::Serialize>(&self, table: &str, login: &str, v: &T) {
        let j = serde_json::to_string(v).expect("sérialisation");
        if let Err(e) = self.c().execute(&format!("INSERT OR REPLACE INTO {table} (login, json) VALUES (?1, ?2)"), params![login, j]) {
            eprintln!("écriture {table} {login} : {e}");
        }
    }

    pub fn profil(&self, login: &str) -> Option<Profil> {
        self.lire("profil", login)
    }

    pub fn ecrire_profil(&self, p: &Profil) {
        self.ecrire("profil", &p.login, p)
    }

    /// Années enregistrées, de la plus ancienne à la plus récente.
    pub fn annees(&self, login: &str) -> Vec<Annee> {
        let c = self.c();
        let Ok(mut st) = c.prepare("SELECT json FROM annee WHERE login = ?1 ORDER BY annee") else { return vec![] };
        let Ok(r) = st.query_map([login], |r| r.get::<_, String>(0)) else { return vec![] };
        r.filter_map(|j| serde_json::from_str(&j.ok()?).ok()).collect()
    }

    pub fn ecrire_annee(&self, login: &str, a: &Annee) {
        let j = serde_json::to_string(a).expect("sérialisation");
        if let Err(e) = self.c().execute("INSERT OR REPLACE INTO annee (login, annee, json) VALUES (?1, ?2, ?3)", params![login, a.annee, j]) {
            eprintln!("écriture année {login} : {e}");
        }
    }

    pub fn depots(&self, login: &str) -> Vec<Depot> {
        self.lire("depots", login).unwrap_or_default()
    }

    pub fn ecrire_depots(&self, login: &str, d: &[Depot]) {
        self.ecrire("depots", login, &d)
    }

    pub fn detail(&self, login: &str) -> Option<Detail> {
        self.lire("detail", login)
    }

    pub fn ecrire_detail(&self, login: &str, d: &Detail) {
        self.ecrire("detail", login, d)
    }

    /// Profils dont la collecte était en file, en cours ou en pause (à reprendre au démarrage).
    pub fn profils_en_cours(&self) -> Vec<String> {
        let c = self.c();
        let Ok(mut st) = c.prepare("SELECT json FROM profil") else { return vec![] };
        let Ok(r) = st.query_map([], |r| r.get::<_, String>(0)) else { return vec![] };
        r.filter_map(|j| serde_json::from_str::<Profil>(&j.ok()?).ok())
            .filter(|p| matches!(p.etat, EtatCollecte::EnFile | EtatCollecte::Rapide | EtatCollecte::Detail { .. } | EtatCollecte::Pause { .. }))
            .map(|p| p.login)
            .collect()
    }
}
