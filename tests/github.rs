mod commun;
use commun::fx;
use devstats::github::*;
use devstats::http::ErreurGh;
use serde_json::{json, Value};

fn v(n: &str) -> Value {
    serde_json::from_str(&fx(n)).unwrap()
}

#[test]
fn utilisateur() {
    let u = parse_user(&v("user_arthur.json")).unwrap().unwrap();
    assert_eq!(u.login, "arthur-pbty");
    assert_eq!(u.typ, "User");
    assert_eq!(u.id.as_deref(), Some("U_kgDOB6UB5w"));
    assert_eq!(u.nom.as_deref(), Some("Arthur"));
    assert_eq!(u.annees, vec![2023, 2024, 2025, 2026]);
    assert_eq!(u.cree_le.unwrap().to_rfc3339(), "2023-03-18T18:56:47+00:00");
    assert!(u.avatar.unwrap().starts_with("https://avatars.githubusercontent.com/"));
}

#[test]
fn organisation_et_inconnu() {
    let o = parse_user(&v("user_organisation.json")).unwrap().unwrap();
    assert_eq!(o.typ, "Organization");
    assert_eq!(parse_user(&v("user_inconnu.json")).unwrap(), None);
}

#[test]
fn annee() {
    let a = parse_annee(&v("annee_arthur_2026.json"), 2026).unwrap();
    assert_eq!((a.annee, a.commits, a.prs, a.issues, a.privees), (2026, 384, 2, 2, 1));
    assert_eq!(a.jours.len(), 365);
    assert_eq!(a.contributions(), 427);
    assert!(a.jours.windows(2).all(|w| w[0].0 < w[1].0));
    assert_eq!(a.par_depot.len(), 40);
    assert!(a.par_depot.iter().all(|d| d.commits > 0 && d.nom.contains('/')));
    assert_eq!(a.depots_prs.len(), 2);
}

#[test]
fn depots() {
    let (d, suite) = parse_depots(&v("depots_arthur.json")).unwrap();
    assert_eq!(d.len(), 46);
    assert_eq!(suite, None);
    assert_eq!(d[0].nom_complet, "arthur-pbty/arthur-pbty");
    assert!(d.iter().all(|x| x.proprio == "arthur-pbty"));
    let r = d.iter().find(|x| x.nom_complet == "arthur-pbty/regates").unwrap();
    assert_eq!(r.langage.as_deref(), Some("Rust"));
    assert_eq!(r.langages[0].0, "Rust");
    assert!(r.commits_total >= 18);
}

#[test]
fn totaux() {
    let t = parse_totaux(&v("totaux_arthur.json")).unwrap();
    assert_eq!((t.prs_ouvertes, t.prs_fusionnees, t.issues, t.contribue_a), (0, 3, 2, 1));
}

#[test]
fn histoires() {
    let h = parse_histoires(&v("histoires_arthur.json")).unwrap();
    assert_eq!(h.len(), 2);
    assert_eq!(h[0].0, "arthur-pbty/regates");
    assert_eq!(h[0].1.len(), 18);
    assert_eq!(h[0].1[0].to_rfc3339(), "2026-12-11T00:35:01+00:00");
    assert_eq!(h[0].2, None);
    assert_eq!(h[1].0, "arthur-pbty/sailstats");
}

#[test]
fn construction_requete_histoires() {
    let q = requete_histoires(&[("o".into(), "r\"x".into(), None), ("a".into(), "b".into(), Some("c 1".into()))]);
    assert!(q.contains(r#"d0: repository(owner: "o", name: "r\"x")"#));
    assert!(q.contains(r#"after: "c 1""#));
    assert!(q.contains("$id: ID!") && q.contains("rateLimit"));
}

#[test]
fn contributeurs_sans_bots() {
    let c = parse_contributeurs(&v("contributeurs_rustlings.json"));
    assert_eq!(c.len(), 98);
    assert!(c.iter().all(|(l, n)| !l.ends_with("[bot]") && *n > 0));
}

#[test]
fn prs_externes() {
    let (n, depots) = parse_recherche_prs(&v("prs_externes_arthur.json"));
    assert_eq!(n, 3);
    assert!(!depots.is_empty() && depots.iter().all(|d| d.contains('/') && !d.starts_with("arthur-pbty/")));
}

#[test]
fn quota() {
    let (reste, limite, _) = parse_quota(&v("user_arthur.json")).unwrap();
    assert_eq!(limite, 5000);
    assert!(reste <= 5000);
}

#[test]
fn erreurs() {
    let e = donnees(&json!({"errors": [{"type": "INTERNAL", "message": "boum"}]})).unwrap_err();
    assert!(matches!(e.downcast_ref::<ErreurGh>(), Some(ErreurGh::Reseau(_))));
    let e = donnees(&json!({"data": null, "errors": [{"type": "RATE_LIMITED", "message": "API rate limit exceeded"}]})).unwrap_err();
    assert!(matches!(e.downcast_ref::<ErreurGh>(), Some(ErreurGh::Quota { .. })));
    assert!(donnees(&v("user_inconnu.json")).is_ok());
}
