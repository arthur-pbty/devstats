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
    let quand = match periode { Periode::Annee(a) => if crate::langue::en() { format!("in {a}") } else { format!("en {a}") }, Periode::Total => (crate::langue::t("depuis le début", "since the beginning")).into() };
    v.push(match periode {
        Periode::Annee(a) => ecran("intro", Fond::Bleu, format!("DevStats · Wrapped {a}"), None, if crate::langue::en() { format!("Your {a} on GitHub") } else { format!("Ton année {a} sur GitHub") }, Some(format!("@{}", p.login))),
        Periode::Total => ecran("intro", Fond::Bleu, "DevStats · Wrapped", None, crate::langue::t("Toute ton histoire sur GitHub", "Your whole story on GitHub"), Some(format!("@{}", p.login))),
    });
    if periode == Periode::Total {
        if let Some(c) = p.cree_le.filter(|_| g.contributions > 0) {
            let premier = t.depots.premier.as_ref().map(|d| if crate::langue::en() { format!("Your oldest public repository: {}.", d.nom()) } else { format!("Ton plus ancien dépôt public : {}.", d.nom()) });
            v.push(ecran("premiere", Fond::Encre, crate::langue::t("Ton premier pas", "Your first step"), Some(c.year().to_string()), crate::langue::t("l'année de ton arrivée sur GitHub", "the year you joined GitHub"), premier));
        }
        let actives = t.progression.annees.iter().filter(|a| a.contributions > 0).count() as u64;
        if actives > 0 {
            v.push(ecran("annees", Fond::Menthe, crate::langue::t("Fidèle au poste", "Still going strong"), Some(actives.to_string()), if actives > 1 { crate::langue::t("années d'activité", "years of activity") } else { crate::langue::t("année d'activité", "year of activity") }, g.annee_record.map(|(a, n)| if crate::langue::en() { format!("Your record year: {a}, with {}.", pluriel(n, "contribution", "contributions")) } else { format!("Ton année record : {a}, avec {}.", pluriel(n, "contribution", "contributions")) })));
        }
    }
    if g.contributions > 0 {
        let mut d = vec![format!("{} · {} · {}", pluriel(g.commits, "commit", "commits"), pluriel(g.prs, "pull request", "pull requests"), pluriel(g.issues, "issue", "issues"))];
        if let (Periode::Annee(a), Some(pr)) = (periode, precedente) {
            let avant = pr.generales.contributions;
            if avant > 0 {
                d.push(if crate::langue::en() { format!("{} compared with {}", super::profil::signe((g.contributions as f64 - avant as f64) / avant as f64 * 100.0), a - 1) } else { format!("{} par rapport à {}", super::profil::signe((g.contributions as f64 - avant as f64) / avant as f64 * 100.0), a - 1) });
            }
        }
        v.push(ecran("contributions", Fond::Corail, if crate::langue::en() { format!("Your activity {quand}") } else { format!("Ton activité {quand}") }, Some(milliers(g.contributions as u64)), if g.contributions > 1 { "contributions" } else { "contribution" }, Some(d.join(". ") + ".")));
    }
    if g.jours_actifs > 0 {
        let serie = g.serie_bornes.map(|(a, b)| if crate::langue::en() { format!("Longest streak: {} ({}).", pluriel(g.serie, crate::langue::t("jour", "day"), crate::langue::t("jours", "days")), dates(a, b)) } else { format!("Plus longue série : {} ({}).", pluriel(g.serie, crate::langue::t("jour", "day"), crate::langue::t("jours", "days")), dates(a, b)) });
        v.push(ecran("jours", Fond::Menthe, crate::langue::t("Présent", "Showing up"), Some(milliers(g.jours_actifs as u64)), if g.jours_actifs > 1 { crate::langue::t("jours actifs", "active days") } else { crate::langue::t("jour actif", "active day") }, serie));
    }
    if let Some(j) = h.jour_favori {
        let mut d = vec![];
        if let Some(x) = h.heure_favorite { d.push(if crate::langue::en() { format!("Your hour: ≈ {x}:00 (Paris time)") } else { format!("Ton heure : ≈ {x} h (heure de Paris)") }); }
        d.push(if crate::langue::en() { format!("{} at weekends", pct(Some(h.weekend.1))) } else { format!("{} le week-end", pct(Some(h.weekend.1))) });
        v.push(ecran("habitudes", Fond::Jaune, crate::langue::t("Ton jour de code", "Your coding day"), Some(nom_jour(j).to_string()), crate::langue::t("ton jour favori", "your favourite day"), Some(d.join(" · ") + ".")));
    }
    if let Some((j, n)) = h.plus_grosse_journee {
        v.push(ecran("record", Fond::Encre, crate::langue::t("Ton record", "Your record"), Some(milliers(n as u64)), if n > 1 { crate::langue::t("contributions en une journée", "contributions in one day") } else { crate::langue::t("contribution en une journée", "contribution in one day") }, Some(if crate::langue::en() { format!("On {}.", dates(j, j)) } else { format!("Le {}.", dates(j, j)) })));
    }
    if let Some(l) = &t.langages.favori {
        let autres: Vec<&str> = match periode {
            Periode::Annee(a) => t.langages.par_annee.iter().find(|x| x.0 == a).map(|x| x.1.iter().skip(1).take(3).map(|y| y.0.as_str()).collect()).unwrap_or_default(),
            Periode::Total => t.langages.repartition.iter().skip(1).take(3).map(|y| y.0.as_str()).collect(),
        };
        let detail = if autres.is_empty() { None } else { Some(if crate::langue::en() { format!("Also: {}.", autres.join(", ")) } else { format!("Et aussi : {}.", autres.join(", ")) }) };
        v.push(ecran("langage", Fond::Bleu, crate::langue::t("Ton langage", "Your language"), Some(l.clone()), pluriel(t.langages.nb, crate::langue::t("langage au total", "language in total"), crate::langue::t("langages au total", "languages in total")), detail));
    }
    let nb_depots = match periode { Periode::Total => t.depots.liste.len() as u32, Periode::Annee(_) => t.depots.crees };
    if nb_depots > 0 {
        let etoile = t.depots.plus_etoile.as_ref().map(|d| if crate::langue::en() { format!("{} in total · your star: {} ({}).", pluriel(g.etoiles, crate::langue::t("étoile", "star"), crate::langue::t("étoiles", "stars")), d.nom(), pluriel(d.etoiles, crate::langue::t("étoile", "star"), crate::langue::t("étoiles", "stars"))) } else { format!("{} au total · ta star : {} ({}).", pluriel(g.etoiles, crate::langue::t("étoile", "star"), crate::langue::t("étoiles", "stars")), d.nom(), pluriel(d.etoiles, crate::langue::t("étoile", "star"), crate::langue::t("étoiles", "stars"))) });
        let texte = match periode { Periode::Total => if nb_depots > 1 { crate::langue::t("dépôts publics", "public repositories") } else { crate::langue::t("dépôt public", "public repository") }, Periode::Annee(_) => if nb_depots > 1 { crate::langue::t("nouveaux dépôts", "new repositories") } else { crate::langue::t("nouveau dépôt", "new repository") } };
        v.push(ecran("depots", Fond::Brume, crate::langue::t("Tes projets", "Your projects"), Some(milliers(nb_depots as u64)), texte, etoile));
    }
    if let Some(c) = t.collab.as_ref().filter(|c| c.nb > 0 || c.prs_externes > 0) {
        let detail = (c.prs_externes > 0).then(|| if crate::langue::en() { format!("{} in other people's repositories.", pluriel(c.prs_externes, crate::langue::t("pull request fusionnée", "merged pull request"), crate::langue::t("pull requests fusionnées", "merged pull requests"))) } else { format!("{} dans les dépôts des autres.", pluriel(c.prs_externes, crate::langue::t("pull request fusionnée", "merged pull request"), crate::langue::t("pull requests fusionnées", "merged pull requests"))) });
        v.push(ecran("collab", Fond::Jaune, crate::langue::t("En équipe", "Teamwork"), Some(format!("≈ {}", milliers(c.nb as u64))), if c.nb > 1 { crate::langue::t("collaborateurs", "collaborators") } else { crate::langue::t("collaborateur", "collaborator") }, detail));
    }
    if g.contributions > 0 {
        v.push(ecran("archetype", Fond::Corail, crate::langue::t("Ton profil de développeur", "Your developer profile"), Some(t.archetype.titre().to_string()), t.archetype.phrase(), None));
    }
    v.push(ecran("recap", Fond::Encre, crate::langue::t("À partager", "To share"), None, crate::langue::t("Ta story est prête", "Your story is ready"), Some((crate::langue::t("Télécharge-la ou partage-la directement.", "Download it or share it directly.")).into())));
    v
}

/// Classes du grand chiffre : « n8 » donne la longueur à faire tenir sur une ligne, pour ne jamais couper un mot en deux.
/// Un texte court tient entier sur sa ligne ; un texte long (« long ») passe à la ligne entre les mots. Une capitale ou un chiffre compte pour 1,2 lettre.
fn classes_chiffre(v: &str) -> String {
    let largeur = |m: &str| m.chars().map(|c| if c.is_uppercase() || c.is_ascii_digit() { 6 } else { 5 }).sum::<usize>().div_ceil(5);
    let court = v.chars().count() <= 9;
    let n = if court { largeur(v) } else { v.split([' ', '-']).map(largeur).max().unwrap_or(0) };
    format!("e-chiffre n{}{}", n.clamp(3, 20), if court { "" } else { " long" })
}

pub fn page(p: &Profil, ecrans: &[Ecran], periode: Periode, cartes: &[&str]) -> String {
    let base = format!("{}/u/{}", crate::langue::p(), p.login);
    let c = cle(periode);
    let png = format!("{base}/story/{c}.png");
    let nom_fichier = format!("devstats-{}-{c}.png", p.login);
    let titre_page = match periode { Periode::Annee(a) => if crate::langue::en() { format!("@{}'s {a} Wrapped — DevStats", p.login) } else { format!("Wrapped {a} de @{} — DevStats", p.login) }, Periode::Total => if crate::langue::en() { format!("@{}'s Wrapped — DevStats", p.login) } else { format!("Wrapped de @{} — DevStats", p.login) } };
    let corps: Markup = html! {
        (DOCTYPE)
        html lang=(crate::langue::t("fr", "en")) {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover";
                script defer src="/_a/v.js" data-website-id="79edec07-94ee-460b-aac0-96d7eadffd69" data-domains="devstats.arthurp.fr" {}
                title { (titre_page) }
                meta name="robots" content="noindex";
                meta name="description" content=(crate::langue::t("Le GitHub Wrapped, à partager.", "The GitHub Wrapped, to share."));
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
                    h1.visuellement-cache { (titre_page) }
                    div.barres aria-hidden="true" { @for _ in ecrans { span { i {} } } }
                    a.fermer href=(base) aria-label=(crate::langue::t("Fermer le Wrapped", "Close the Wrapped")) { "×" }
                    @for (i, e) in ecrans.iter().enumerate() {
                        section class={"ecran " (e.fond.classe())} data-ecran=(e.cle) aria-hidden=[(i > 0).then_some("true")] {
                            div.ecran-corps {
                                p.e-surtitre { (e.surtitre) }
                                @if let Some(c) = &e.chiffre {
                                    p class=(classes_chiffre(c)) { (c) }
                                }
                                @if !e.texte.is_empty() { p.e-texte { (e.texte) } }
                                @if let Some(d) = &e.detail { p.e-detail { (d) } }
                                @if e.cle == "recap" {
                                    img.e-story src=(png) alt=(crate::langue::t("Ta story DevStats", "Your DevStats story")) width="1080" height="1920";
                                    div.e-actions {
                                        button.bouton #partager type="button" hidden { (crate::langue::t("Partager", "Share")) }
                                        a.bouton.secondaire #telecharger href=(png) download=(nom_fichier) { (crate::langue::t("Télécharger", "Download")) }
                                        a.bouton.secondaire href=(base) { (crate::langue::t("Voir toutes mes stats", "See all my stats")) }
                                    }
                                    @if !cartes.is_empty() {
                                        p.e-cartes { (crate::langue::t("Cartes carrées : ", "Square cards: ")) @for (i, k) in cartes.iter().enumerate() { @if i > 0 { " · " } a href={ (base) "/carte/" (c) "/" (k) ".png" } download={ "devstats-" (p.login) "-" (c) "-" (k) ".png" } { (libelle_carte(k)) } } }
                                    }
                                }
                            }
                            p.e-marque { "DEV" b { "STATS." } " " span { "@" (p.login) } }
                        }
                    }
                    button.zone.precedent type="button" aria-label=(crate::langue::t("Écran précédent", "Previous screen")) {}
                    button.zone.suivant type="button" aria-label=(crate::langue::t("Écran suivant", "Next screen")) {}
                }
                script src=(url("js/wrapped.js")) {}
            }
        }
    };
    crate::langue::insecables(&corps.into_string())
}

pub fn libelle_carte(k: &str) -> &'static str {
    match k {
        "contributions" => "contributions",
        "langage" => crate::langue::t("langage", "language"),
        "serie" => crate::langue::t("série", "streak"),
        "journee" => crate::langue::t("record du jour", "best day"),
        "etoiles" => crate::langue::t("étoiles", "stars"),
        "habitudes" => crate::langue::t("habitudes", "habits"),
        "annee" => crate::langue::t("année", "year"),
        "chaleur" => crate::langue::t("calendrier", "calendar"),
        _ => crate::langue::t("carte", "card"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_mot_le_plus_long_regle_la_taille() {
        for (texte, classes) in [
            ("17", "e-chiffre n3"),
            ("Rust", "e-chiffre n5"),
            ("vendredi", "e-chiffre n8"),
            ("2023", "e-chiffre n5"),
            ("top 46 %", "e-chiffre n9"),
            ("OSIRIS HABITABLE", "e-chiffre n11 long"),
            ("Bassin d'Arcachon", "e-chiffre n11 long"),
            ("Anticonstitutionnellement", "e-chiffre n20 long"),
        ] {
            assert_eq!(classes_chiffre(texte), classes, "{texte}");
        }
    }
}
