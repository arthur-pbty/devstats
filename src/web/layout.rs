//! Gabarit commun : barre du haut du portfolio, bloc « Mes sites », pied de page.

use crate::assets::url;
use maud::{html, Markup, DOCTYPE};

#[derive(Default)]
pub struct Page<'a> {
    pub titre: &'a str,
    pub description: &'a str,
    pub chemin: &'a str,
    pub noindex: bool,
    pub scripts: &'a [&'a str],
    pub og_image: Option<String>,
}

pub fn page(p: Page, corps: Markup) -> String {
    html! {
        (DOCTYPE)
        html lang="fr" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { (p.titre) }
                meta name="description" content=(p.description);
                @if p.noindex { meta name="robots" content="noindex"; }
                link rel="canonical" href={ (crate::SITE) (p.chemin) };
                meta property="og:title" content=(p.titre);
                meta property="og:description" content=(p.description);
                meta property="og:type" content="website";
                @if let Some(img) = &p.og_image {
                    meta property="og:image" content={ (crate::SITE) (img) };
                    meta name="twitter:card" content="summary_large_image";
                }
                meta name="theme-color" content="#f8f7f2";
                link rel="preload" href=(url("fonts/dm-sans.woff2")) as="font" type="font/woff2" crossorigin;
                link rel="icon" href="/favicon.svg" type="image/svg+xml";
                link rel="stylesheet" href=(url("css/site.css"));
                link rel="stylesheet" href=(url("css/devstats.css"));
            }
            body {
                header.topbar {
                    a.brand href="/" { "DEV" b { "STATS." } }
                    nav aria-label="Navigation principale" {
                        a href="/" { "Rechercher" }
                        a href="/a-propos" { "À propos" }
                    }
                    (super::mes_sites::bouton())
                }
                main.page-stack #contenu { (corps) }
                (super::mes_sites::mes_sites(crate::SITE))
                footer.website-footer {
                    span { "DevStats · un projet d'" a href="https://portfolio.arthurp.fr" { "Arthur Puechberty" } }
                    span { "Données publiques de l'API GitHub · site non affilié à GitHub" }
                }
                @for s in p.scripts { script src=(url(s)) {} }
            }
        }
    }
    .into_string()
}

/// Page simple (erreur, information) : un titre et un paragraphe.
pub fn message(titre: &str, h: &str, corps: Markup) -> String {
    page(
        Page { titre, description: "DevStats", chemin: "/", noindex: true, ..Default::default() },
        html! {
            section.sheet {
                div.section-top { span.kicker { "DevStats" } span.index-mark { "—" } }
                div.title-row { h2.heading { (h) span.point { "." } } }
                div.texte { (corps) }
            }
        },
    )
}
