//! Page d'accueil : un seul champ de recherche.

use super::layout::{page, Page};
use maud::{html, Markup};

pub fn formulaire(valeur: &str, erreur: Option<&str>) -> Markup {
    html! {
        form.recherche action=(crate::langue::lien("/recherche")) method="get" role="search" {
            label for="q" { (crate::langue::t("Ton pseudo GitHub ou le lien de ton profil", "Your GitHub username or profile link")) }
            div.recherche-ligne {
                input #q type="search" name="q" value=(valeur) required minlength="1" maxlength="200" autocomplete="off" autocapitalize="off" spellcheck="false"
                    placeholder="torvalds · github.com/torvalds";
                button.bouton type="submit" { (crate::langue::t("Voir mes stats", "See my stats")) }
            }
            @if let Some(e) = erreur { p.erreur role="alert" { (e) } }
        }
    }
}

pub fn page_accueil(valeur: &str, erreur: Option<&str>) -> String {
    page(
        Page {
            titre: (crate::langue::t("DevStats — ton activité GitHub, en chiffres", "DevStats — your GitHub activity, in numbers")),
            description: (crate::langue::t("Toute ton activité GitHub en un tableau de bord : contributions, séries, langages, dépôts, collaborations, records et ton GitHub Wrapped à partager.", "All your GitHub activity in one dashboard: contributions, streaks, languages, repositories, collaborations, records and your GitHub Wrapped to share.")),
            chemin: "/",
            jsonld: Some(serde_json::json!({
                "@context": "https://schema.org",
                "@type": "WebApplication",
                "name": "DevStats",
                "url": format!("{}{}", crate::SITE, crate::langue::lien("/")),
                "description": (crate::langue::t("Toute ton activité GitHub en un tableau de bord : contributions, séries, langages, dépôts, collaborations, records et ton GitHub Wrapped à partager.", "All your GitHub activity in one dashboard: contributions, streaks, languages, repositories, collaborations, records and your GitHub Wrapped to share.")),
                "applicationCategory": "DeveloperApplication",
                "operatingSystem": (crate::langue::t("Tous (navigateur web)", "Any (web browser)")),
                "inLanguage": (crate::langue::t("fr-FR", "en")),
                "isAccessibleForFree": true,
                "offers": { "@type": "Offer", "price": "0", "priceCurrency": "EUR" },
                "author": { "@type": "Person", "name": "Arthur Puechberty", "url": "https://portfolio.arthurp.fr" }
            })),
            ..Default::default()
        },
        html! {
            section.sheet.cover.accueil {
                div.cover-left {
                    div.cover-issue { span { "DevStats" } span.slash {} span { (crate::langue::t("Pour tous les comptes GitHub", "For every GitHub account")) } }
                    div.cover-title {
                        h1 { span { (crate::langue::t("Ton activité", "Your GitHub")) } span { (crate::langue::t("GitHub.", "activity.")) } }
                        span.turn { (crate::langue::t("en chiffres, en records, en story.", "in numbers, in records, in a story.")) }
                    }
                    div.cover-desc {
                        span.star { "✳" }
                        div {
                            p { (crate::langue::t("Contributions, séries, langages, dépôts, collaborations, progression année après année. Et ton ", "Contributions, streaks, languages, repositories, collaborations, year-on-year progress. And your ")) b { "GitHub Wrapped" } (crate::langue::t(" à partager en story.", " to share as a story.")) }
                            (formulaire(valeur, erreur))
                        }
                    }
                }
                div.cover-right {
                    ol.etapes {
                        li { b { "01" } span { (crate::langue::t("Tu donnes ton pseudo ou le lien de ton profil.", "You enter your username or profile link.")) } }
                        li { b { "02" } span { (crate::langue::t("DevStats lit ton activité publique sur GitHub.", "DevStats reads your public activity on GitHub.")) } }
                        li { b { "03" } span { (crate::langue::t("Tu explores tes stats et partages ton Wrapped.", "You explore your stats and share your Wrapped.")) } }
                    }
                }
            }
        },
    )
}
