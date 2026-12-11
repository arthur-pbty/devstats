#![allow(dead_code)]
use axum::{body::Body, http::Request, Router};
use http_body_util::BodyExt;
use tower::ServiceExt;

pub async fn get(app: &Router, uri: &str) -> (u16, String, String) {
    requete(app, Request::get(uri).body(Body::empty()).unwrap()).await
}

pub async fn get_ip(app: &Router, uri: &str, ip: &str) -> (u16, String, String) {
    requete(app, Request::get(uri).header("x-forwarded-for", ip).body(Body::empty()).unwrap()).await
}

pub async fn requete(app: &Router, req: Request<Body>) -> (u16, String, String) {
    let r = app.clone().oneshot(req).await.unwrap();
    let statut = r.status().as_u16();
    let entete = r.headers().get("location").or(r.headers().get("content-type")).map(|v| v.to_str().unwrap().to_string()).unwrap_or_default();
    let corps = r.into_body().collect().await.unwrap().to_bytes();
    (statut, entete, String::from_utf8_lossy(&corps).into_owned())
}

pub fn fx(n: &str) -> String {
    std::fs::read_to_string(format!("{}/tests/fixtures/{n}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

fn json(n: &str) -> serde_json::Value {
    serde_json::from_str(&fx(n)).unwrap()
}

/// Remplit la base avec le profil réel enregistré (`arthur-pbty`), années 2025 et 2026.
pub fn remplir(db: &devstats::db::Db, etat: devstats::model::EtatCollecte, avec_detail: bool) {
    use devstats::github::*;
    let u = parse_user(&json("user_arthur.json")).unwrap().unwrap();
    let mut p = devstats::model::Profil::nouveau("arthur-pbty");
    p.id = u.id;
    p.nom = u.nom;
    p.avatar = u.avatar;
    p.cree_le = u.cree_le;
    p.annees = vec![2025, 2026];
    p.maj_le = Some(chrono::Utc::now());
    p.etat = etat;
    db.ecrire_profil(&p);
    db.ecrire_annee("arthur-pbty", &parse_annee(&json("annee_arthur_2025.json"), 2025).unwrap());
    db.ecrire_annee("arthur-pbty", &parse_annee(&json("annee_arthur_2026.json"), 2026).unwrap());
    db.ecrire_depots("arthur-pbty", &parse_depots(&json("depots_arthur.json")).unwrap().0);
    if avec_detail {
        let t = parse_totaux(&json("totaux_arthur.json")).unwrap();
        let commits = parse_histoires(&json("histoires_arthur.json")).unwrap().into_iter().flat_map(|(d, dates, _)| dates.into_iter().map(move |date| devstats::model::Commit { depot: d.clone(), date })).collect();
        let (n, depots) = parse_recherche_prs(&json("prs_externes_arthur.json"));
        db.ecrire_detail(
            "arthur-pbty",
            &devstats::model::Detail { commits, collabs: vec![devstats::model::Collab { login: "ami".into(), depots: 2, commits: 5 }], nb_collab: 1, prs_externes: n, depots_prs_externes: depots, prs_ouvertes: t.prs_ouvertes, prs_fusionnees: t.prs_fusionnees, issues: t.issues, contribue_a: t.contribue_a },
        );
    }
}
