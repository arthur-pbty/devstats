//! Wrapped : des écrans plein écran façon stories, pour une année ou depuis le début.

use super::composants::*;
use crate::assets::url;
use crate::model::Profil;
use crate::stats::calendrier::nom_jour;
use crate::stats::{Periode, Tableau};
use chrono::Datelike;
use maud::{html, Markup, DOCTYPE};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fond {
    Bleu,
    Corail,
    Menthe,
    Jaune,
    Brume,
    Encre,
}

impl Fond {
    pub fn classe(&self) -> &'static str {
        match self {
            Fond::Bleu => "f-bleu",
            Fond::Corail => "f-corail",
            Fond::Menthe => "f-menthe",
            Fond::Jaune => "f-jaune",
            Fond::Brume => "f-brume",
            Fond::Encre => "f-encre",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Ecran {
    pub cle: &'static str,
    pub fond: Fond,
    pub surtitre: String,
    pub chiffre: Option<String>,
    pub texte: String,
    pub detail: Option<String>,
}

fn ecran(cle: &'static str, fond: Fond, surtitre: impl Into<String>, chiffre: Option<String>, texte: impl Into<String>, detail: Option<String>) -> Ecran {
    Ecran { cle, fond, surtitre: surtitre.into(), chiffre, texte: texte.into(), detail }
}

/// `"2026"` → Annee(2026) ; `"total"` → Total ; sinon None.
pub fn cle_periode(cle: &str) -> Option<Periode> {
    if cle == "total" { Some(Periode::Total) } else { cle.parse().ok().filter(|a| (2008..3000).contains(a)).map(Periode::Annee) }
}

pub fn cle(p: Periode) -> String {
    match p {
        Periode::Total => "total".into(),
        Periode::Annee(a) => a.to_string(),
    }
}

/// Écrans du Wrapped ; un écran n'existe que si sa donnée existe.
pub fn ecrans(p: &Profil, t: &Tableau, precedente: Option<&Tableau>, periode: Periode) -> Vec<Ecran> {
    let g = &t.generales;
    let h = &t.habitudes;
    let mut v = vec![];
    let quand = match periode { Periode::Annee(a) => format!("en {a}"), Periode::Total => "depuis le début".into() };
    v.push(match periode {
        Periode::Annee(a) => ecran("intro", Fond::Bleu, format!("DevStats · Wrapped {a}"), None, format!("Ton année {a} sur GitHub"), Some(format!("@{}", p.login))),
        Periode::Total => ecran("intro", Fond::Bleu, "DevStats · Wrapped", None, "Toute ton histoire sur GitHub", Some(format!("@{}", p.login))),
    });
    if periode == Periode::Total {
        if let Some(c) = p.cree_le.filter(|_| g.contributions > 0) {
            let premier = t.depots.premier.as_ref().map(|d| format!("Ton plus ancien dépôt public : {}.", d.nom()));
            v.push(ecran("premiere", Fond::Encre, "Ton premier pas", Some(c.year().to_string()), "l'année de ton arrivée sur GitHub", premier));
        }
        let actives = t.progression.annees.iter().filter(|a| a.contributions > 0).count() as u64;
        if actives > 0 {
            v.push(ecran("annees", Fond::Menthe, "Fidèle au poste", Some(actives.to_string()), if actives > 1 { "années d'activité" } else { "année d'activité" }, g.annee_record.map(|(a, n)| format!("Ton année record : {a}, avec {}.", pluriel(n, "contribution", "contributions")))));
        }
    }
    if g.contributions > 0 {
        let mut d = vec![format!("{} · {} · {}", pluriel(g.commits, "commit", "commits"), pluriel(g.prs, "pull request", "pull requests"), pluriel(g.issues, "issue", "issues"))];
        if let (Periode::Annee(a), Some(pr)) = (periode, precedente) {
            let avant = pr.generales.contributions;
            if avant > 0 {
                d.push(format!("{} par rapport à {}", super::profil::signe((g.contributions as f64 - avant as f64) / avant as f64 * 100.0), a - 1));
            }
        }
        v.push(ecran("contributions", Fond::Corail, format!("Ton activité {quand}"), Some(milliers(g.contributions as u64)), if g.contributions > 1 { "contributions" } else { "contribution" }, Some(d.join(". ") + ".")));
    }
    if g.jours_actifs > 0 {
        let serie = g.serie_bornes.map(|(a, b)| format!("Plus longue série : {} ({}).", pluriel(g.serie, "jour", "jours"), dates(a, b)));
        v.push(ecran("jours", Fond::Menthe, "Présent", Some(milliers(g.jours_actifs as u64)), if g.jours_actifs > 1 { "jours actifs" } else { "jour actif" }, serie));
    }
    if let Some(j) = h.jour_favori {
        let mut d = vec![];
        if let Some(x) = h.heure_favorite { d.push(format!("Ton heure : ≈ {x} h (heure de Paris)")); }
        d.push(format!("{} le week-end", pct(Some(h.weekend.1))));
        v.push(ecran("habitudes", Fond::Jaune, "Ton jour de code", Some(nom_jour(j).to_string()), "ton jour favori", Some(d.join(" · ") + ".")));
    }
    if let Some((j, n)) = h.plus_grosse_journee {
        v.push(ecran("record", Fond::Encre, "Ton record", Some(milliers(n as u64)), if n > 1 { "contributions en une journée" } else { "contribution en une journée" }, Some(format!("Le {}.", dates(j, j)))));
    }
    if let Some(l) = &t.langages.favori {
        let autres: Vec<&str> = match periode {
            Periode::Annee(a) => t.langages.par_annee.iter().find(|x| x.0 == a).map(|x| x.1.iter().skip(1).take(3).map(|y| y.0.as_str()).collect()).unwrap_or_default(),
            Periode::Total => t.langages.repartition.iter().skip(1).take(3).map(|y| y.0.as_str()).collect(),
        };
        let detail = if autres.is_empty() { None } else { Some(format!("Et aussi : {}.", autres.join(", "))) };
        v.push(ecran("langage", Fond::Bleu, "Ton langage", Some(l.clone()), pluriel(t.langages.nb, "langage au total", "langages au total"), detail));
    }
    let nb_depots = match periode { Periode::Total => t.depots.liste.len() as u32, Periode::Annee(_) => t.depots.crees };
    if nb_depots > 0 {
        let etoile = t.depots.plus_etoile.as_ref().map(|d| format!("{} au total · ta star : {} ({}).", pluriel(g.etoiles, "étoile", "étoiles"), d.nom(), pluriel(d.etoiles, "étoile", "étoiles")));
        let texte = match periode { Periode::Total => if nb_depots > 1 { "dépôts publics" } else { "dépôt public" }, Periode::Annee(_) => if nb_depots > 1 { "nouveaux dépôts" } else { "nouveau dépôt" } };
        v.push(ecran("depots", Fond::Brume, "Tes projets", Some(milliers(nb_depots as u64)), texte, etoile));
    }
    if let Some(c) = t.collab.as_ref().filter(|c| c.nb > 0 || c.prs_externes > 0) {
        let detail = (c.prs_externes > 0).then(|| format!("{} dans les dépôts des autres.", pluriel(c.prs_externes, "pull request fusionnée", "pull requests fusionnées")));
        v.push(ecran("collab", Fond::Jaune, "En équipe", Some(format!("≈ {}", milliers(c.nb as u64))), if c.nb > 1 { "collaborateurs" } else { "collaborateur" }, detail));
    }
    if g.contributions > 0 {
        v.push(ecran("archetype", Fond::Corail, "Ton profil de développeur", Some(t.archetype.titre().to_string()), t.archetype.phrase(), None));
    }
    v.push(ecran("recap", Fond::Encre, "À partager", None, "Ta story est prête", Some("Télécharge-la ou partage-la directement.".into())));
    v
}

pub fn page(p: &Profil, ecrans: &[Ecran], periode: Periode, cartes: &[&str]) -> String {
    let base = format!("/u/{}", p.login);
    let c = cle(periode);
    let png = format!("{base}/story/{c}.png");
    let nom_fichier = format!("devstats-{}-{c}.png", p.login);
    let titre_page = match periode { Periode::Annee(a) => format!("Wrapped {a} de @{} — DevStats", p.login), Periode::Total => format!("Wrapped de @{} — DevStats", p.login) };
    let corps: Markup = html! {
        (DOCTYPE)
        html lang="fr" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover";
                title { (titre_page) }
                meta name="robots" content="noindex";
                meta name="description" content="Le GitHub Wrapped, à partager.";
                meta property="og:title" content=(titre_page);
                meta property="og:image" content={ (crate::SITE) (png) };
                meta property="og:type" content="website";
                meta name="twitter:card" content="summary_large_image";
                meta name="theme-color" content="#1e252b";
                link rel="icon" href="/favicon.svg" type="image/svg+xml";
                link rel="stylesheet" href=(url("css/site.css"));
                link rel="stylesheet" href=(url("css/wrapped.css"));
            }
            body.wrapped {
                main.stories #stories data-png=(png) data-nom=(nom_fichier) {
                    div.barres aria-hidden="true" { @for _ in ecrans { span { i {} } } }
                    a.fermer href=(base) aria-label="Fermer le Wrapped" { "×" }
                    @for (i, e) in ecrans.iter().enumerate() {
                        section class={"ecran " (e.fond.classe())} data-ecran=(e.cle) aria-hidden=[(i > 0).then_some("true")] {
                            div.ecran-corps {
                                p.e-surtitre { (e.surtitre) }
                                @if let Some(c) = &e.chiffre {
                                    p class={"e-chiffre" @if c.chars().count() > 9 { " long" }} { (c) }
                                }
                                @if !e.texte.is_empty() { p.e-texte { (e.texte) } }
                                @if let Some(d) = &e.detail { p.e-detail { (d) } }
                                @if e.cle == "recap" {
                                    img.e-story src=(png) alt="Ta story DevStats" width="1080" height="1920";
                                    div.e-actions {
                                        button.bouton #partager type="button" hidden { "Partager" }
                                        a.bouton.secondaire #telecharger href=(png) download=(nom_fichier) { "Télécharger" }
                                        a.bouton.secondaire href=(base) { "Voir toutes mes stats" }
                                    }
                                    @if !cartes.is_empty() {
                                        p.e-cartes { "Cartes carrées : " @for (i, k) in cartes.iter().enumerate() { @if i > 0 { " · " } a href={ (base) "/carte/" (c) "/" (k) ".png" } download={ "devstats-" (p.login) "-" (c) "-" (k) ".png" } { (libelle_carte(k)) } } }
                                    }
                                }
                            }
                            p.e-marque { "DEV" b { "STATS." } " " span { "@" (p.login) } }
                        }
                    }
                    button.zone.precedent type="button" aria-label="Écran précédent" {}
                    button.zone.suivant type="button" aria-label="Écran suivant" {}
                }
                script src=(url("js/wrapped.js")) {}
            }
        }
    };
    corps.into_string()
}

pub fn libelle_carte(k: &str) -> &'static str {
    match k {
        "contributions" => "contributions",
        "langage" => "langage",
        "serie" => "série",
        "journee" => "record du jour",
        "etoiles" => "étoiles",
        "habitudes" => "habitudes",
        "annee" => "année",
        "chaleur" => "calendrier",
        _ => "carte",
    }
}
