mod commun;
use async_trait::async_trait;
use commun::fx;
use devstats::collecte::{FileCollecte, Refus};
use devstats::db::Db;
use devstats::http::{ErreurGh, Fetch};
use devstats::model::{EtatCollecte, Profil};
use regex::Regex;
use serde_json::{json, Value};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

fn v(n: &str) -> Value {
    serde_json::from_str(&fx(n)).unwrap()
}

fn quota(reste: u32) -> Value {
    json!({ "limit": 5000, "remaining": reste, "resetAt": (chrono::Utc::now() + chrono::Duration::seconds(10)).to_rfc3339() })
}

/// Faux GitHub : répond d'après le contenu de la requête ; appels notés.
#[derive(Default)]
struct Faux {
    appels: Mutex<Vec<String>>,
    quota_bas_une_fois: AtomicBool,
    panne_apres: Option<usize>,
    jeton_refuse: bool,
    n: AtomicUsize,
}

#[async_trait]
impl Fetch for Faux {
    async fn graphql(&self, q: &str, vars: Value) -> anyhow::Result<Value> {
        let n = self.n.fetch_add(1, Ordering::SeqCst);
        if self.jeton_refuse {
            return Err(ErreurGh::Jeton.into());
        }
        if self.panne_apres.is_some_and(|m| n >= m) {
            return Err(ErreurGh::Reseau("HTTP 502".into()).into());
        }
        let login = vars["login"].as_str().unwrap_or("").to_string();
        let mut r = if q.contains("repositoryOwner") {
            self.appels.lock().unwrap().push(format!("user {login}"));
            match login.as_str() {
                "arthur-pbty" => v("user_arthur.json"),
                "github" => v("user_organisation.json"),
                _ => v("user_inconnu.json"),
            }
        } else if q.contains("contributionsCollection(from") {
            let a = vars["from"].as_str().unwrap()[..4].to_string();
            self.appels.lock().unwrap().push(format!("annee {a}"));
            match a.as_str() {
                "2026" => v("annee_arthur_2026.json"),
                "2025" => v("annee_arthur_2025.json"),
                _ => json!({"data": {"user": {"contributionsCollection": {"totalCommitContributions": 0, "contributionCalendar": {"weeks": []}, "commitContributionsByRepository": [], "pullRequestContributionsByRepository": []}}}}),
            }
        } else if q.contains("repositories(first") {
            self.appels.lock().unwrap().push("depots".into());
            v("depots_arthur.json")
        } else if q.contains("ouvertes:") {
            v("totaux_arthur.json")
        } else if q.contains("history(first") {
            let re = Regex::new(r#"(d\d+): repository\(owner: "([^"]+)", name: "([^"]+)"\)"#).unwrap();
            let mut data = serde_json::Map::new();
            for c in re.captures_iter(q) {
                data.insert(c[1].to_string(), json!({"nameWithOwner": format!("{}/{}", &c[2], &c[3]), "defaultBranchRef": {"target": {"history": {"pageInfo": {"hasNextPage": false, "endCursor": null}, "nodes": [{"authoredDate": "2026-05-04T20:00:00Z"}, {"authoredDate": "2026-05-05T20:30:00Z"}]}}}}));
            }
            self.appels.lock().unwrap().push(format!("histoires {}", data.len()));
            json!({ "data": data })
        } else {
            panic!("requête inattendue : {q}")
        };
        let bas = self.quota_bas_une_fois.swap(false, Ordering::SeqCst);
        r["data"]["rateLimit"] = quota(if bas { 100 } else { 4900 });
        Ok(r)
    }

    async fn rest(&self, chemin: &str) -> anyhow::Result<Option<Value>> {
        self.n.fetch_add(1, Ordering::SeqCst);
        self.appels.lock().unwrap().push(format!("rest {}", chemin.split('?').next().unwrap()));
        if chemin.starts_with("/search/issues") {
            return Ok(Some(v("prs_externes_arthur.json")));
        }
        if chemin.ends_with("/contributors?per_page=100") {
            return Ok(Some(json!([{"login": "arthur-pbty", "type": "User", "contributions": 10}, {"login": "Ami", "type": "User", "contributions": 3}, {"login": "dependabot[bot]", "type": "Bot", "contributions": 9}])));
        }
        Ok(None)
    }
}

async fn attendre_fin(db: &Db, login: &str) -> EtatCollecte {
    for _ in 0..20000 {
        if let Some(p) = db.profil(login) {
            if matches!(p.etat, EtatCollecte::Pret | EtatCollecte::Echec(_) | EtatCollecte::Introuvable | EtatCollecte::Organisation) {
                return p.etat;
            }
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    panic!("collecte jamais terminée : {:?}", db.profil(login).map(|p| p.etat));
}

#[tokio::test(start_paused = true)]
async fn collecte_complete() {
    let db = Db::memoire();
    let f = Arc::new(Faux::default());
    let file = FileCollecte::demarrer(db.clone(), f.clone());
    file.demander("arthur-pbty", false).unwrap();
    assert_eq!(attendre_fin(&db, "arthur-pbty").await, EtatCollecte::Pret);
    let p = db.profil("arthur-pbty").unwrap();
    assert_eq!(p.nom.as_deref(), Some("Arthur"));
    assert_eq!(p.id.as_deref(), Some("U_kgDOB6UB5w"));
    assert_eq!(p.annees, vec![2023, 2024, 2025, 2026]);
    assert!(p.maj_le.is_some());
    assert_eq!(db.annees("arthur-pbty").len(), 4);
    assert_eq!(db.depots("arthur-pbty").len(), 46);
    let d = db.detail("arthur-pbty").unwrap();
    assert_eq!((d.prs_fusionnees, d.issues, d.prs_externes), (3, 2, 3));
    assert!(!d.commits.is_empty());
    assert_eq!(d.collabs[0].login, "ami");
    assert!(d.nb_collab >= 1);
    assert!(!d.collabs.iter().any(|c| c.login == "arthur-pbty" || c.login.contains("[bot]")));
}

#[tokio::test(start_paused = true)]
async fn inconnu_et_organisation() {
    let db = Db::memoire();
    let f = Arc::new(Faux::default());
    let file = FileCollecte::demarrer(db.clone(), f.clone());
    file.demander("zz-personne", false).unwrap();
    file.demander("github", false).unwrap();
    assert_eq!(attendre_fin(&db, "zz-personne").await, EtatCollecte::Introuvable);
    assert_eq!(attendre_fin(&db, "github").await, EtatCollecte::Organisation);
}

#[tokio::test(start_paused = true)]
async fn pause_quand_le_quota_baisse() {
    let db = Db::memoire();
    let f = Arc::new(Faux::default());
    f.quota_bas_une_fois.store(true, Ordering::SeqCst);
    let file = FileCollecte::demarrer(db.clone(), f.clone());
    file.demander("arthur-pbty", false).unwrap();
    let mut vu_pause = false;
    for _ in 0..2000 {
        if matches!(db.profil("arthur-pbty").map(|p| p.etat), Some(EtatCollecte::Pause { .. })) {
            vu_pause = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(1)).await;
    }
    assert!(vu_pause);
    assert_eq!(attendre_fin(&db, "arthur-pbty").await, EtatCollecte::Pret);
}

#[tokio::test(start_paused = true)]
async fn panne_en_detail_garde_les_donnees_rapides() {
    let db = Db::memoire();
    // user, 4 années, dépôts, puis panne
    let f = Arc::new(Faux { panne_apres: Some(6), ..Default::default() });
    let file = FileCollecte::demarrer(db.clone(), f.clone());
    file.demander("arthur-pbty", false).unwrap();
    assert!(matches!(attendre_fin(&db, "arthur-pbty").await, EtatCollecte::Echec(_)));
    assert_eq!(db.annees("arthur-pbty").len(), 4);
    assert_eq!(db.depots("arthur-pbty").len(), 46);
}

#[tokio::test(start_paused = true)]
async fn jeton_refuse_signale() {
    let db = Db::memoire();
    let f = Arc::new(Faux { jeton_refuse: true, ..Default::default() });
    let file = FileCollecte::demarrer(db.clone(), f.clone());
    file.demander("arthur-pbty", false).unwrap();
    assert!(matches!(attendre_fin(&db, "arthur-pbty").await, EtatCollecte::Echec(_)));
    assert!(file.sante().jeton_refuse);
}

#[tokio::test(start_paused = true)]
async fn mise_a_jour_ne_redemande_que_deux_annees() {
    let db = Db::memoire();
    let f = Arc::new(Faux::default());
    let file = FileCollecte::demarrer(db.clone(), f.clone());
    file.demander("arthur-pbty", false).unwrap();
    attendre_fin(&db, "arthur-pbty").await;
    let mut p = db.profil("arthur-pbty").unwrap();
    p.maj_le = Some(chrono::Utc::now() - chrono::Duration::days(3));
    db.ecrire_profil(&p);
    f.appels.lock().unwrap().clear();
    file.demander("arthur-pbty", false).unwrap();
    tokio::time::sleep(Duration::from_millis(20)).await;
    attendre_fin(&db, "arthur-pbty").await;
    let appels = f.appels.lock().unwrap().clone();
    let annees: Vec<_> = appels.iter().filter(|a| a.starts_with("annee")).collect();
    assert_eq!(annees, vec!["annee 2025", "annee 2026"], "{appels:?}");
}

#[tokio::test]
async fn file_pleine_et_trop_recent() {
    let db = Db::memoire();
    let f = Arc::new(Faux::default());
    let file = FileCollecte::en_attente(db.clone(), f.clone());
    for i in 0..50 {
        file.demander(&format!("u{i}"), false).unwrap();
    }
    assert_eq!(file.demander("u999", false), Err(Refus::FilePleine));
    assert_eq!(file.position("u3"), Some(4));
    assert!(file.demander("u3", false).is_ok());
    let mut p = Profil::nouveau("recent");
    p.maj_le = Some(chrono::Utc::now() - chrono::Duration::minutes(30));
    p.etat = EtatCollecte::Pret;
    db.ecrire_profil(&p);
    let file2 = FileCollecte::en_attente(db.clone(), f.clone());
    assert_eq!(file2.demander("recent", true), Err(Refus::TropRecent));
}

#[tokio::test(start_paused = true)]
async fn reprise_apres_redemarrage() {
    let db = Db::memoire();
    let mut p = Profil::nouveau("arthur-pbty");
    p.etat = EtatCollecte::Detail { faits: 3, total: 18 };
    db.ecrire_profil(&p);
    let f = Arc::new(Faux::default());
    let _file = FileCollecte::demarrer(db.clone(), f.clone());
    assert_eq!(attendre_fin(&db, "arthur-pbty").await, EtatCollecte::Pret);
}
