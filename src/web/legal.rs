//! Mentions légales et confidentialité (texte commun aux sites d'arthurp.fr, adapté à DevStats).

use super::layout;
use maud::{html, Markup};

fn page(titre: &str, description: &str, chemin: &str, h1: &str, corps: Markup) -> String {
    layout::page(
        layout::Page { titre, description, chemin, ..Default::default() },
        html! {
            section.sheet.legal {
                div.section-top { span.kicker { "Informations du site" } span.index-mark { "§" } }
                div.title-row { h2.heading { (h1) span.point { "." } } }
                div.texte { (corps) }
            }
        },
    )
}

pub fn mentions_legales() -> String {
    page(
        "Mentions légales — DevStats",
        "Mentions légales de devstats.arthurp.fr : éditeur, hébergement, sources des données.",
        "/mentions-legales",
        "Mentions légales",
        html! {
            h3 { "Éditeur du site" }
            p { "Arthur Puechberty" br; "DevStats est un projet personnel et non commercial." br; "Contact : " a href="https://contact.arthurp.fr" { "contact.arthurp.fr" } " ou " a href="mailto:contact@arthurp.fr" { "contact@arthurp.fr" } }
            h3 { "Hébergement et nom de domaine" }
            p { "Ce site est hébergé sur une infrastructure informatique personnelle (auto-hébergement), administrée par l'éditeur du site en France." }
            p { "Le nom de domaine " strong { "arthurp.fr" } " est enregistré auprès d'" strong { "OVHcloud" } " en qualité de bureau d'enregistrement. OVHcloud n'héberge pas les pages de ce site." }
            h3 { "Sources des données" }
            p { "Les statistiques sont calculées à partir des données publiques de l'API de " a href="https://github.com" { "GitHub" } ". DevStats n'est ni affilié à GitHub ni approuvé par lui ; GitHub est une marque de GitHub, Inc." }
            h3 { "Propriété intellectuelle" }
            p { "Le code, les textes et les éléments graphiques propres à ce site sont réservés, sauf mention contraire. Les avatars restent la propriété de leurs auteurs. Les marques citées restent la propriété de leurs titulaires." }
            h3 { "Liens externes" }
            p { "Le site propose des liens vers GitHub et les autres sites d'arthurp.fr. Leur contenu et leurs pratiques de confidentialité relèvent de leurs éditeurs respectifs." }
        },
    )
}

pub fn confidentialite() -> String {
    page(
        "Confidentialité — DevStats",
        "Confidentialité sur devstats.arthurp.fr : données des comptes GitHub, retrait d'un profil, aucun cookie.",
        "/confidentialite",
        "Confidentialité",
        html! {
            h3 { "Pour les visiteurs" }
            p { "Ce site ne dépose aucun cookie, ne contient aucun outil de statistiques ni de publicité et ne crée aucun compte." }
            ul {
                li { "Le pseudo saisi dans la recherche est transmis par le serveur à l'API de GitHub pour trouver le profil ; il n'est pas conservé à part." }
                li { "Pour limiter les abus, le serveur garde en mémoire l'adresse IP des visiteurs qui lancent la collecte d'un nouveau profil (10 par heure au plus), pendant une heure, sans l'écrire sur disque." }
                li { "Sur une page de profil, l'avatar est chargé directement depuis les serveurs de GitHub (avatars.githubusercontent.com), qui reçoivent à cette occasion l'adresse IP du visiteur (voir la " a href="https://docs.github.com/fr/site-policy/privacy-policies/github-general-privacy-statement" { "déclaration de confidentialité de GitHub" } ")." }
                li { "Les polices sont servies depuis ce site : aucune requête n'est faite à Google Fonts ni à un autre service tiers." }
                li { "Comme tout serveur web, le reverse proxy peut conserver brièvement des journaux techniques (adresse IP, date, page demandée) pour la sécurité et le bon fonctionnement du site." }
            }
            h3 { "Pour les développeurs dont le profil est affiché" }
            p { "DevStats traite des données personnelles des comptes GitHub, sous la responsabilité de l'éditeur du site :" }
            ul {
                li { strong { "Données : " } "pseudo, nom affiché, avatar, calendrier de contributions, dépôts publics, langages, nombres de pull requests et d'issues, heures des commits publics et contributeurs des mêmes dépôts. Ni e-mail, ni localisation, ni biographie ne sont conservés." }
                li { strong { "Source : " } "les données publiques de l'API GitHub ; un profil n'est collecté que lorsqu'un visiteur le recherche." }
                li { strong { "Finalité : " } "présenter l'activité de chaque développeur (statistiques, records, Wrapped). Aucune utilisation commerciale, aucune revente." }
                li { strong { "Base légale : " } "l'intérêt légitime à mettre en valeur une activité que le développeur a rendue publique." }
                li { strong { "Conservation : " } "tant que le profil reste consulté ; il est mis à jour à partir de GitHub quand il a plus de 24 heures. Les pages de profil ne sont pas référencées par les moteurs de recherche." }
            }
            p { "Vous pouvez demander l'accès à vos données, leur rectification ou le " strong { "retrait de votre profil" } " (opposition) : écrivez via " a href="https://contact.arthurp.fr" { "contact.arthurp.fr" } " ou à " a href="mailto:contact@arthurp.fr" { "contact@arthurp.fr" } " en indiquant votre pseudo GitHub. Un profil retiré n'est plus affiché ni collecté. Vous pouvez aussi adresser une réclamation à la " a href="https://www.cnil.fr" { "CNIL" } "." }
            h3 { "Contact" }
            p { "Pour toute question : " a href="https://contact.arthurp.fr" { "contact.arthurp.fr" } " ou " a href="mailto:contact@arthurp.fr" { "contact@arthurp.fr" } "." }
        },
    )
}
