//! Requêtes GitHub (GraphQL et REST) et lecture des réponses.

use crate::http::ErreurGh;
use crate::model::{Annee, ContribDepot, Depot};
use anyhow::Result;
use chrono::{DateTime, NaiveDate, Utc};
use serde_json::Value;

pub const Q_USER: &str = include_str!("gql/user.graphql");
pub const Q_ANNEE: &str = include_str!("gql/annee.graphql");
pub const Q_DEPOTS: &str = include_str!("gql/depots.graphql");
pub const Q_TOTAUX: &str = include_str!("gql/totaux.graphql");

/// Partie `data` d'une réponse GraphQL ; erreur typée si GitHub refuse ou échoue.
/// Les erreurs `NOT_FOUND` accompagnées de données restent acceptées (compte inconnu, organisation).
pub fn donnees(v: &Value) -> Result<&Value> {
    let erreurs = v["errors"].as_array().cloned().unwrap_or_default();
    if erreurs.iter().any(|e| e["type"] == "RATE_LIMITED") {
        return Err(ErreurGh::Quota { reprise: parse_quota(v).map(|q| q.2).unwrap_or_else(|| Utc::now() + chrono::Duration::hours(1)) }.into());
    }
    match v.get("data") {
        Some(d) if !d.is_null() => {
            if let Some(e) = erreurs.iter().find(|e| e["type"] != "NOT_FOUND") {
                return Err(ErreurGh::Reseau(format!("GraphQL : {}", e["message"].as_str().unwrap_or("erreur"))).into());
            }
            Ok(d)
        }
        _ => Err(ErreurGh::Reseau(format!("GraphQL : {}", erreurs.first().and_then(|e| e["message"].as_str()).unwrap_or("réponse sans données"))).into()),
    }
}

/// Quota restant, limite et date de réinitialisation.
pub fn parse_quota(v: &Value) -> Option<(u32, u32, DateTime<Utc>)> {
    let r = &v["data"]["rateLimit"];
    Some((r["remaining"].as_u64()? as u32, r["limit"].as_u64()? as u32, r["resetAt"].as_str()?.parse().ok()?))
}

#[derive(Debug, Clone, PartialEq)]
pub struct UserBrut {
    pub login: String,
    pub id: Option<String>,
    /// `User` ou `Organization`.
    pub typ: String,
    pub nom: Option<String>,
    pub avatar: Option<String>,
    pub cree_le: Option<DateTime<Utc>>,
    pub annees: Vec<i32>,
}

fn s(v: &Value) -> Option<String> {
    v.as_str().map(str::to_string)
}

fn n(v: &Value) -> u32 {
    v.as_u64().unwrap_or(0) as u32
}

/// `None` si aucun compte ne porte ce pseudo.
pub fn parse_user(v: &Value) -> Result<Option<UserBrut>> {
    let d = donnees(v)?;
    let o = &d["repositoryOwner"];
    let u = &d["user"];
    if o.is_null() && u.is_null() {
        return Ok(None);
    }
    if u.is_null() {
        return Ok(Some(UserBrut { login: s(&o["login"]).unwrap_or_default(), id: None, typ: s(&o["__typename"]).unwrap_or_default(), nom: None, avatar: None, cree_le: None, annees: vec![] }));
    }
    let mut annees: Vec<i32> = u["contributionsCollection"]["contributionYears"].as_array().map(|a| a.iter().filter_map(|x| x.as_i64()).map(|x| x as i32).collect()).unwrap_or_default();
    annees.sort();
    Ok(Some(UserBrut {
        login: s(&u["login"]).unwrap_or_default(),
        id: s(&u["id"]),
        typ: "User".into(),
        nom: s(&u["name"]).filter(|x| !x.trim().is_empty()),
        avatar: s(&u["avatarUrl"]),
        cree_le: u["createdAt"].as_str().and_then(|x| x.parse().ok()),
        annees,
    }))
}

pub fn parse_annee(v: &Value, annee: i32) -> Result<Annee> {
    let c = &donnees(v)?["user"]["contributionsCollection"];
    if c.is_null() {
        return Err(ErreurGh::Reseau("année : compte disparu".into()).into());
    }
    let mut jours: Vec<(NaiveDate, u32)> = c["contributionCalendar"]["weeks"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|w| w["contributionDays"].as_array().cloned().unwrap_or_default())
        .filter_map(|j| Some((j["date"].as_str()?.parse().ok()?, n(&j["contributionCount"]))))
        .filter(|(d, _): &(NaiveDate, u32)| chrono::Datelike::year(d) == annee)
        .collect();
    jours.sort();
    jours.dedup_by_key(|j| j.0);
    let par_depot = c["commitContributionsByRepository"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|x| {
            let r = &x["repository"];
            ContribDepot {
                nom: s(&r["nameWithOwner"]).unwrap_or_default(),
                proprio: s(&r["owner"]["login"]).unwrap_or_default(),
                langage: s(&r["primaryLanguage"]["name"]),
                commits: n(&x["contributions"]["totalCount"]),
                fork: r["isFork"].as_bool().unwrap_or(false),
            }
        })
        .filter(|d| !d.nom.is_empty())
        .collect();
    let depots_prs = c["pullRequestContributionsByRepository"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|x| Some((s(&x["repository"]["nameWithOwner"])?, s(&x["repository"]["owner"]["login"])?)))
        .collect();
    Ok(Annee {
        annee,
        jours,
        commits: n(&c["totalCommitContributions"]),
        prs: n(&c["totalPullRequestContributions"]),
        issues: n(&c["totalIssueContributions"]),
        revues: n(&c["totalPullRequestReviewContributions"]),
        privees: n(&c["restrictedContributionsCount"]),
        par_depot,
        depots_prs,
    })
}

/// Une page de dépôts possédés et le curseur de la suivante.
pub fn parse_depots(v: &Value) -> Result<(Vec<Depot>, Option<String>)> {
    let r = &donnees(v)?["user"]["repositories"];
    let depots = r["nodes"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|x| {
            Some(Depot {
                nom_complet: s(&x["nameWithOwner"])?,
                proprio: s(&x["owner"]["login"])?,
                description: s(&x["description"]).filter(|d| !d.trim().is_empty()),
                fork: x["isFork"].as_bool().unwrap_or(false),
                archive: x["isArchived"].as_bool().unwrap_or(false),
                etoiles: n(&x["stargazerCount"]),
                forks: n(&x["forkCount"]),
                cree_le: x["createdAt"].as_str()?.parse().ok()?,
                pousse_le: x["pushedAt"].as_str().and_then(|p| p.parse().ok()),
                langage: s(&x["primaryLanguage"]["name"]),
                langages: x["languages"]["edges"].as_array().into_iter().flatten().filter_map(|e| Some((s(&e["node"]["name"])?, e["size"].as_u64()?))).collect(),
                commits_total: n(&x["defaultBranchRef"]["target"]["history"]["totalCount"]),
            })
        })
        .collect();
    let suite = if r["pageInfo"]["hasNextPage"].as_bool() == Some(true) { s(&r["pageInfo"]["endCursor"]) } else { None };
    Ok((depots, suite))
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Totaux {
    pub prs_ouvertes: u32,
    pub prs_fusionnees: u32,
    pub issues: u32,
    pub contribue_a: u32,
}

pub fn parse_totaux(v: &Value) -> Result<Totaux> {
    let u = &donnees(v)?["user"];
    Ok(Totaux {
        prs_ouvertes: n(&u["ouvertes"]["totalCount"]),
        prs_fusionnees: n(&u["fusionnees"]["totalCount"]),
        issues: n(&u["issues"]["totalCount"]),
        contribue_a: n(&u["repositoriesContributedTo"]["totalCount"]),
    })
}

fn chaine_gql(s: &str) -> String {
    serde_json::to_string(s).expect("chaîne")
}

/// Requête des commits de l'utilisateur (variable `$id`) dans plusieurs dépôts : alias `d0`, `d1`…
/// Chaque élément : (propriétaire, nom, curseur de reprise).
pub fn requete_histoires(lots: &[(String, String, Option<String>)]) -> String {
    let mut q = String::from("query($id: ID!) {\n");
    for (i, (o, r, c)) in lots.iter().enumerate() {
        let apres = c.as_deref().map(|c| format!(", after: {}", chaine_gql(c))).unwrap_or_default();
        q += &format!(
            "  d{i}: repository(owner: {}, name: {}) {{ nameWithOwner defaultBranchRef {{ target {{ ... on Commit {{ history(first: 100{apres}, author: {{ id: $id }}) {{ pageInfo {{ hasNextPage endCursor }} nodes {{ authoredDate }} }} }} }} }} }}\n",
            chaine_gql(o),
            chaine_gql(r)
        );
    }
    q += "  rateLimit { limit remaining resetAt }\n}\n";
    q
}

/// Commits d'un dépôt : (dépôt, dates des commits, curseur de la page suivante).
pub type Histoire = (String, Vec<DateTime<Utc>>, Option<String>);

/// Une histoire par alias, dans l'ordre.
pub fn parse_histoires(v: &Value) -> Result<Vec<Histoire>> {
    let d = donnees(v)?;
    let mut out = vec![];
    for i in 0.. {
        let Some(r) = d.get(format!("d{i}")) else { break };
        if r.is_null() {
            out.push((String::new(), vec![], None));
            continue;
        }
        let h = &r["defaultBranchRef"]["target"]["history"];
        let dates = h["nodes"].as_array().into_iter().flatten().filter_map(|x| x["authoredDate"].as_str()?.parse().ok()).collect();
        let suite = if h["pageInfo"]["hasNextPage"].as_bool() == Some(true) { s(&h["pageInfo"]["endCursor"]) } else { None };
        out.push((s(&r["nameWithOwner"]).unwrap_or_default(), dates, suite));
    }
    Ok(out)
}

/// Contributeurs humains d'un dépôt (pseudo, commits).
pub fn parse_contributeurs(v: &Value) -> Vec<(String, u32)> {
    v.as_array()
        .into_iter()
        .flatten()
        .filter(|c| c["type"] != "Bot")
        .filter_map(|c| Some((s(&c["login"])?.to_lowercase(), n(&c["contributions"]))))
        .filter(|(l, _)| !l.ends_with("[bot]"))
        .collect()
}

/// Recherche des PR fusionnées hors de ses dépôts : (total, dépôts distincts `proprio/nom`).
pub fn parse_recherche_prs(v: &Value) -> (u32, Vec<String>) {
    let mut depots: Vec<String> = v["items"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|i| i["repository_url"].as_str()?.strip_prefix("https://api.github.com/repos/").map(str::to_string))
        .collect();
    depots.sort();
    depots.dedup();
    (n(&v["total_count"]), depots)
}
