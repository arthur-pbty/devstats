//! Page d'accueil : un seul champ de recherche.

use super::layout::{page, Page};
use maud::{html, Markup};

pub fn formulaire(valeur: &str, erreur: Option<&str>) -> Markup {
    html! {
        form.recherche action="/recherche" method="get" role="search" {
            label for="q" { "Ton pseudo GitHub ou le lien de ton profil" }
            div.recherche-ligne {
                input #q type="search" name="q" value=(valeur) required minlength="1" maxlength="200" autocomplete="off" autocapitalize="off" spellcheck="false"
                    placeholder="torvalds · github.com/torvalds";
                button.bouton type="submit" { "Voir mes stats" }
            }
            @if let Some(e) = erreur { p.erreur role="alert" { (e) } }
        }
    }
}

pub fn page_accueil(valeur: &str, erreur: Option<&str>) -> String {
    page(
        Page {
            titre: "DevStats — ton activité GitHub, en chiffres",
            description: "Toute ton activité GitHub en un tableau de bord : contributions, séries, langages, dépôts, collaborations, records et ton GitHub Wrapped à partager.",
            chemin: "/",
            jsonld: Some(serde_json::json!({
                "@context": "https://schema.org",
                "@type": "WebApplication",
                "name": "DevStats",
                "url": format!("{}/", crate::SITE),
                "description": "Toute ton activité GitHub en un tableau de bord : contributions, séries, langages, dépôts, collaborations, records et ton GitHub Wrapped à partager.",
                "applicationCategory": "DeveloperApplication",
                "operatingSystem": "Tous (navigateur web)",
                "inLanguage": "fr-FR",
                "isAccessibleForFree": true,
                "offers": { "@type": "Offer", "price": "0", "priceCurrency": "EUR" },
                "author": { "@type": "Person", "name": "Arthur Puechberty", "url": "https://portfolio.arthurp.fr" }
            })),
            ..Default::default()
        },
        html! {
            section.sheet.cover.accueil {
                div.cover-left {
                    div.cover-issue { span { "DevStats" } span.slash {} span { "Pour tous les comptes GitHub" } }
                    div.cover-title {
                        h1 { span { "Ton activité" } span { "GitHub." } }
                        span.turn { "en chiffres, en records, en story." }
                    }
                    div.cover-desc {
                        span.star { "✳" }
                        div {
                            p { "Contributions, séries, langages, dépôts, collaborations, progression année après année. Et ton " b { "GitHub Wrapped" } " à partager en story." }
                            (formulaire(valeur, erreur))
                        }
                    }
                }
                div.cover-right {
                    ol.etapes {
                        li { b { "01" } span { "Tu donnes ton pseudo ou le lien de ton profil." } }
                        li { b { "02" } span { "DevStats lit ton activité publique sur GitHub." } }
                        li { b { "03" } span { "Tu explores tes stats et partages ton Wrapped." } }
                    }
                }
            }
        },
    )
}
