//! Gabarit commun : barre du haut du portfolio, bloc « Mes sites », pied de page.

use crate::assets::url;
use maud::{html, Markup, PreEscaped, DOCTYPE};

#[derive(Default)]
pub struct Page<'a> {
    pub titre: &'a str,
    pub description: &'a str,
    pub chemin: &'a str,
    pub noindex: bool,
    pub scripts: &'a [&'a str],
    pub og_image: Option<String>,
    /// Données structurées schema.org (JSON-LD) de la page.
    pub jsonld: Option<serde_json::Value>,
}

/// Bouton FR/EN de la barre du haut et bandeau de suggestion, vers `autre` (la page dans l'autre langue).
pub fn bouton_langue(autre: &str) -> Markup {
    html! {
        @if crate::langue::en() {
            a.lang-switch href=(autre) hreflang="fr" lang="fr" title="Lire cette page en français" { "FR" }
        } @else {
            a.lang-switch href=(autre) hreflang="en" lang="en" title="Read this page in English" { "EN" }
        }
    }
}

pub fn bandeau_langue(autre: &str) -> Markup {
    html! {
        @if crate::langue::en() {
            aside.lang-hint data-lang-hint="fr" hidden lang="fr" { p { "Cette page existe aussi en français." } a href=(autre) hreflang="fr" { "Lire en français" } button type="button" aria-label="Fermer" { "×" } }
        } @else {
            aside.lang-hint data-lang-hint="en" hidden lang="en" { p { "This page is also available in English." } a href=(autre) hreflang="en" { "Read in English" } button type="button" aria-label="Close" { "×" } }
        }
    }
}

pub fn page(p: Page, corps: Markup) -> String {
    use crate::langue::{en, lien, t};
    // `chemin` peut déjà porter le préfixe /en (pages de profil) : on repart du chemin français.
    let fr = match p.chemin.strip_prefix("/en") {
        Some("") | Some("/") => "/".to_string(),
        Some(r) if r.starts_with('/') => r.to_string(),
        _ => p.chemin.to_string(),
    };
    let (chemin_fr, chemin_en) = crate::langue::alterne(&fr);
    let (ici, autre) = if en() { (chemin_en.clone(), chemin_fr.clone()) } else { (chemin_fr.clone(), chemin_en.clone()) };
    let doc = html! {
        (DOCTYPE)
        html lang=(t("fr", "en")) {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                script defer src="/_a/v.js" data-website-id="79edec07-94ee-460b-aac0-96d7eadffd69" data-domains="devstats.arthurp.fr" {}
                title { (p.titre) }
                meta name="description" content=(p.description);
                @if p.noindex { meta name="robots" content="noindex"; }
                @if !p.noindex {
                    link rel="canonical" href={ (crate::SITE) (ici) };
                    meta property="og:url" content={ (crate::SITE) (ici) };
                    link rel="alternate" hreflang="fr" href={ (crate::SITE) (chemin_fr) };
                    link rel="alternate" hreflang="en" href={ (crate::SITE) (chemin_en) };
                    link rel="alternate" hreflang="x-default" href={ (crate::SITE) (chemin_fr) };
                }
                meta property="og:title" content=(p.titre);
                meta property="og:description" content=(p.description);
                meta property="og:type" content="website";
                meta property="og:locale" content=(t("fr_FR", "en_GB"));
                meta property="og:locale:alternate" content=(t("en_GB", "fr_FR"));
                meta property="og:site_name" content="DevStats";
                @match &p.og_image {
                    Some(img) => { meta property="og:image" content={ (crate::SITE) (img) }; }
                    None => {
                        meta property="og:image" content={ (crate::SITE) (url(t("og/card.jpg", "og/card-en.jpg"))) };
                        meta property="og:image:width" content="1200";
                        meta property="og:image:height" content="630";
                    }
                }
                meta name="twitter:card" content="summary_large_image";
                @if let Some(j) = &p.jsonld {
                    script type="application/ld+json" { (PreEscaped(serde_json::to_string(j).expect("json").replace('<', "\\u003c"))) }
                }
                meta name="theme-color" content="#f8f7f2";
                link rel="preload" href=(url("fonts/dm-sans.woff2")) as="font" type="font/woff2" crossorigin;
                link rel="icon" href="/favicon.svg" type="image/svg+xml";
                link rel="stylesheet" href=(url("css/site.css"));
                link rel="stylesheet" href=(url("css/devstats.css"));
            }
            body {
                a.skip-link href="#contenu" { (crate::langue::t("Aller au contenu principal", "Skip to main content")) }
                header.topbar {
                    a.brand href=(lien("/")) { "DEV" b { "STATS." } }
                    nav aria-label=(crate::langue::t("Navigation principale", "Main navigation")) {
                        a href=(lien("/")) { (crate::langue::t("Rechercher", "Search")) }
                        a href=(lien("/a-propos")) { (crate::langue::t("À propos", "About")) }
                    }
                    div.topbar-actions {
                        (bouton_langue(&autre))
                        (super::mes_sites::bouton())
                    }
                }
                main.page-stack #contenu { (corps) }
                (super::mes_sites::mes_sites(crate::SITE))
                (bandeau_langue(&autre))
                footer.website-footer {
                    span { (crate::langue::t("DevStats · un projet d'", "DevStats · a project by ")) a href="https://portfolio.arthurp.fr" { "Arthur Puechberty" } }
                    span { (crate::langue::t("Données publiques de l'API GitHub · site non affilié à GitHub", "Public data from the GitHub API · not affiliated with GitHub")) }
                    span.liens-legaux { a href=(t("/mentions-legales", "/en/legal-notice")) { (crate::langue::t("Mentions légales", "Legal notice")) } " · " a href=(t("/confidentialite", "/en/privacy")) { (crate::langue::t("Confidentialité", "Privacy")) } }
                }
                script src=(url("js/langue.js")) {}
                @for s in p.scripts { script src=(url(s)) {} }
            }
        }
    };
    crate::langue::insecables(&doc.into_string())
}

/// Page simple (erreur, information) : un titre et un paragraphe.
pub fn message(titre: &str, h: &str, corps: Markup) -> String {
    page(
        Page { titre, description: "DevStats", chemin: "/", noindex: true, ..Default::default() },
        html! {
            section.sheet {
                div.section-top { span.kicker { "DevStats" } span.index-mark { "—" } }
                div.title-row { h1.heading { (h) span.point { "." } } }
                div.texte { (corps) }
            }
        },
    )
}
