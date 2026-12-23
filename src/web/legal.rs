//! Mentions légales et confidentialité (texte commun aux sites d'arthurp.fr, adapté à DevStats), en français et en anglais.

use super::layout;
use crate::langue::{en, t};
use maud::{html, Markup};

fn page(titre: &str, description: &str, chemin: &str, h1: &str, corps: Markup) -> String {
    layout::page(
        layout::Page { titre, description, chemin, ..Default::default() },
        html! {
            section.sheet.legal {
                div.section-top { span.kicker { (t("Informations du site", "Site information")) } span.index-mark { "§" } }
                div.title-row { h1.heading { (h1) span.point { "." } } }
                div.texte { (corps) }
            }
        },
    )
}

pub fn mentions_legales() -> String {
    if en() {
        return page(
            "Legal notice — DevStats",
            "Legal notice for devstats.arthurp.fr: publisher, hosting, data sources.",
            "/mentions-legales",
            "Legal notice",
            html! {
                h2 { "Publisher" }
                p { "Arthur Puechberty" br; "DevStats is a personal, non-commercial project." br; "Contact: " a href="https://contact.arthurp.fr/en/" { "contact.arthurp.fr" } " or " a href="mailto:contact@arthurp.fr" { "contact@arthurp.fr" } }
                h2 { "Hosting and domain name" }
                p { "This site is hosted on personal computing infrastructure (self-hosting), run by the publisher in France." }
                p { "The domain name " strong { "arthurp.fr" } " is registered with " strong { "OVHcloud" } " as registrar. OVHcloud does not host the pages of this site." }
                h2 { "Data sources" }
                p { "Statistics are calculated from public data of the " a href="https://github.com" { "GitHub" } " API. DevStats is neither affiliated with nor endorsed by GitHub; GitHub is a trademark of GitHub, Inc." }
                h2 { "Intellectual property" }
                p { "The code, texts and graphic elements specific to this site are reserved unless stated otherwise. Avatars remain the property of their authors. Trademarks mentioned remain the property of their owners." }
                h2 { "External links" }
                p { "The site links to GitHub and to the other arthurp.fr sites. Their content and privacy practices are the responsibility of their respective publishers." }
                p { "The French version of this notice is the reference version." }
            },
        );
    }
    page(
        "Mentions légales — DevStats",
        "Mentions légales de devstats.arthurp.fr : éditeur, hébergement, sources des données.",
        "/mentions-legales",
        "Mentions légales",
        html! {
            h2 { "Éditeur du site" }
            p { "Arthur Puechberty" br; "DevStats est un projet personnel et non commercial." br; "Contact : " a href="https://contact.arthurp.fr" { "contact.arthurp.fr" } " ou " a href="mailto:contact@arthurp.fr" { "contact@arthurp.fr" } }
            h2 { "Hébergement et nom de domaine" }
            p { "Ce site est hébergé sur une infrastructure informatique personnelle (auto-hébergement), administrée par l'éditeur du site en France." }
            p { "Le nom de domaine " strong { "arthurp.fr" } " est enregistré auprès d'" strong { "OVHcloud" } " en qualité de bureau d'enregistrement. OVHcloud n'héberge pas les pages de ce site." }
            h2 { "Sources des données" }
            p { "Les statistiques sont calculées à partir des données publiques de l'API de " a href="https://github.com" { "GitHub" } ". DevStats n'est ni affilié à GitHub ni approuvé par lui ; GitHub est une marque de GitHub, Inc." }
            h2 { "Propriété intellectuelle" }
            p { "Le code, les textes et les éléments graphiques propres à ce site sont réservés, sauf mention contraire. Les avatars restent la propriété de leurs auteurs. Les marques citées restent la propriété de leurs titulaires." }
            h2 { "Liens externes" }
            p { "Le site propose des liens vers GitHub et les autres sites d'arthurp.fr. Leur contenu et leurs pratiques de confidentialité relèvent de leurs éditeurs respectifs." }
        },
    )
}

pub fn confidentialite() -> String {
    if en() {
        return page(
            "Privacy — DevStats",
            "Privacy on devstats.arthurp.fr: GitHub account data, removing a profile, no cookies.",
            "/confidentialite",
            "Privacy",
            html! {
                h2 { "For visitors" }
                p { "This site sets no cookies, contains no advertising and creates no accounts." }
                ul {
                    li { "Visits are counted with Audience, a home-made tool hosted on my own server: no cookies, no advertising or resale, and the IP address is not stored. It is only used, in memory, to work out the country, to filter out bots and abuse, and to recognise the same visitor within a day; the next day, nothing can link their visits any more. Statistics are anonymous: page viewed, date and time, country, language, browser, operating system, device type, screen size and referring site or campaign, plus clicks on links (only the destination domain), downloads (only the file name) and form submissions (without their content). They are deleted after 25 months. If your browser asks not to be tracked, nothing is counted." }
                    li { "The username typed in the search is sent by the server to the GitHub API to find the profile; it is not stored separately." }
                    li { "To limit abuse, the server keeps in memory the IP address of visitors who start collecting a new profile (10 per hour at most), for one hour, without writing it to disk." }
                    li { "On a profile page, the avatar is loaded directly from GitHub's servers (avatars.githubusercontent.com), which receive the visitor's IP address in the process (see the " a href="https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement" { "GitHub privacy statement" } ")." }
                    li { "Fonts are served from this site: no request is made to Google Fonts or any other third-party service." }
                    li { "The English or French version you choose is remembered by the address itself (/en/ for English). If you close the language suggestion banner, that choice is kept in your browser's local storage (lang-hint-dismissed) and never sent to the server." }
                    li { "Like any web server, the reverse proxy may briefly keep technical logs (IP address, date, page requested) for security and to keep the site running." }
                }
                h2 { "For developers whose profile is shown" }
                p { "DevStats processes personal data from GitHub accounts, under the responsibility of the site's publisher:" }
                ul {
                    li { strong { "Data: " } "username, display name, avatar, contribution calendar, public repositories, languages, numbers of pull requests and issues, times of public commits and contributors to the same repositories. No email, location or bio is kept." }
                    li { strong { "Source: " } "public data from the GitHub API; a profile is only collected when a visitor searches for it." }
                    li { strong { "Purpose: " } "presenting each developer's activity (statistics, records, Wrapped). No commercial use, no resale." }
                    li { strong { "Legal basis: " } "legitimate interest in showcasing activity the developer has made public." }
                    li { strong { "Retention: " } "as long as the profile is viewed; it is refreshed from GitHub when it is more than 24 hours old. Profile pages are not indexed by search engines." }
                }
                p { "You can ask to access your data, correct it or " strong { "remove your profile" } " (objection): write via " a href="https://contact.arthurp.fr/en/" { "contact.arthurp.fr" } " or to " a href="mailto:contact@arthurp.fr" { "contact@arthurp.fr" } " with your GitHub username. A removed profile is no longer shown or collected. You can also lodge a complaint with the " a href="https://www.cnil.fr/en" { "CNIL" } ", the French data protection authority." }
                h2 { "Contact" }
                p { "For any question: " a href="https://contact.arthurp.fr/en/" { "contact.arthurp.fr" } " or " a href="mailto:contact@arthurp.fr" { "contact@arthurp.fr" } "." }
                p { "The French version of this policy is the reference version." }
            },
        );
    }
    page(
        "Confidentialité — DevStats",
        "Confidentialité sur devstats.arthurp.fr : données des comptes GitHub, retrait d'un profil, aucun cookie.",
        "/confidentialite",
        "Confidentialité",
        html! {
            h2 { "Pour les visiteurs" }
            p { "Ce site ne dépose aucun cookie, ne contient aucune publicité et ne crée aucun compte." }
            ul {
                li { "Les visites sont comptées avec Audience, un outil maison hébergé sur mon propre serveur : sans cookie, sans publicité ni revente, et sans enregistrer l'adresse IP. Elle sert seulement, en mémoire, à déduire le pays, à écarter les robots et les abus, et à reconnaître un même visiteur au cours de la journée ; le lendemain, plus rien ne permet de faire le lien. Les statistiques sont anonymes : page vue, date et heure, pays, langue, navigateur, système, type d'appareil, taille d'écran et site ou campagne d'origine, ainsi que les clics sur les liens (seulement le domaine visé), les téléchargements (seulement le nom du fichier) et les envois de formulaire (sans leur contenu). Elles sont effacées après 25 mois. Si votre navigateur demande à ne pas être suivi, rien n'est compté." }
                li { "Le pseudo saisi dans la recherche est transmis par le serveur à l'API de GitHub pour trouver le profil ; il n'est pas conservé à part." }
                li { "Pour limiter les abus, le serveur garde en mémoire l'adresse IP des visiteurs qui lancent la collecte d'un nouveau profil (10 par heure au plus), pendant une heure, sans l'écrire sur disque." }
                li { "Sur une page de profil, l'avatar est chargé directement depuis les serveurs de GitHub (avatars.githubusercontent.com), qui reçoivent à cette occasion l'adresse IP du visiteur (voir la " a href="https://docs.github.com/fr/site-policy/privacy-policies/github-general-privacy-statement" { "déclaration de confidentialité de GitHub" } ")." }
                li { "Les polices sont servies depuis ce site : aucune requête n'est faite à Google Fonts ni à un autre service tiers." }
                li { strong { "Choix de langue : " } "la version française ou anglaise se choisit par l'adresse (/en/ pour l'anglais). Si vous fermez le bandeau qui propose l'autre langue, ce choix est gardé dans le stockage local de votre navigateur (lang-hint-dismissed) et n'est jamais envoyé au serveur." }
                li { "Comme tout serveur web, le reverse proxy peut conserver brièvement des journaux techniques (adresse IP, date, page demandée) pour la sécurité et le bon fonctionnement du site." }
            }
            h2 { "Pour les développeurs dont le profil est affiché" }
            p { "DevStats traite des données personnelles des comptes GitHub, sous la responsabilité de l'éditeur du site :" }
            ul {
                li { strong { "Données : " } "pseudo, nom affiché, avatar, calendrier de contributions, dépôts publics, langages, nombres de pull requests et d'issues, heures des commits publics et contributeurs des mêmes dépôts. Ni e-mail, ni localisation, ni biographie ne sont conservés." }
                li { strong { "Source : " } "les données publiques de l'API GitHub ; un profil n'est collecté que lorsqu'un visiteur le recherche." }
                li { strong { "Finalité : " } "présenter l'activité de chaque développeur (statistiques, records, Wrapped). Aucune utilisation commerciale, aucune revente." }
                li { strong { "Base légale : " } "l'intérêt légitime à mettre en valeur une activité que le développeur a rendue publique." }
                li { strong { "Conservation : " } "tant que le profil reste consulté ; il est mis à jour à partir de GitHub quand il a plus de 24 heures. Les pages de profil ne sont pas référencées par les moteurs de recherche." }
            }
            p { "Vous pouvez demander l'accès à vos données, leur rectification ou le " strong { "retrait de votre profil" } " (opposition) : écrivez via " a href="https://contact.arthurp.fr" { "contact.arthurp.fr" } " ou à " a href="mailto:contact@arthurp.fr" { "contact@arthurp.fr" } " en indiquant votre pseudo GitHub. Un profil retiré n'est plus affiché ni collecté. Vous pouvez aussi adresser une réclamation à la " a href="https://www.cnil.fr" { "CNIL" } "." }
            h2 { "Contact" }
            p { "Pour toute question : " a href="https://contact.arthurp.fr" { "contact.arthurp.fr" } " ou " a href="mailto:contact@arthurp.fr" { "contact@arthurp.fr" } "." }
        },
    )
}
