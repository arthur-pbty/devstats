//! Bloc « Mes sites », commun aux onze sites d'arthurp.fr (référence : plan harmonisation-sites du dépôt portfolio).

use maud::{html, Markup};

/// (adresse, nom, phrase, nom anglais, phrase anglaise), dans l'ordre du bloc.
pub const SITES: [(&str, &str, &str, &str, &str); 11] = [
    ("https://arthurp.fr", "Le hub", "Le point de départ vers tout le reste.", "The hub", "The starting point for everything else."),
    ("https://portfolio.arthurp.fr", "Portfolio", "Qui je suis : la voile et l'informatique.", "Portfolio", "Who I am: sailing and computing."),
    ("https://regates.arthurp.fr", "Régates", "Tous mes résultats de voile depuis 2018.", "Regattas", "All my sailing results since 2018."),
    ("https://sailstats.arthurp.fr", "SailStats", "Le parcours en régate de chaque licencié FFVoile.", "SailStats", "The racing record of every FFVoile member."),
    ("https://devstats.arthurp.fr", "DevStats", "L'activité GitHub de n'importe quel développeur.", "DevStats", "The GitHub activity of any developer."),
    ("https://homelab.arthurp.fr", "Homelab", "Le serveur que j'ai monté chez moi, en direct.", "Homelab", "The server I built at home, live."),
    ("https://links.arthurp.fr", "Liens", "Tous mes réseaux sur une page.", "Links", "All my socials on one page."),
    ("https://contact.arthurp.fr", "Contact", "M'écrire, pour un projet ou un partenariat.", "Contact", "Write to me about a project or a partnership."),
    ("https://clock.arthurp.fr", "Clock", "Horloge, minuteur et réveil dans le navigateur.", "Clock", "Clock, timer and alarm in your browser."),
    ("https://gant.arthurp.fr", "Le gant", "Le gant qui joue à pierre, feuille, ciseaux.", "The glove", "The glove that plays rock, paper, scissors."),
    ("https://plugins.arthurp.fr", "Plugins", "Mes plugins pour la barre d'Omarchy.", "Plugins", "My plugins for the Omarchy bar."),
];

/// Bouton de la barre du haut qui descend vers le bloc.
pub fn bouton() -> Markup {
    html! { a.vers-mes-sites href="#mes-sites" { span.vms-tous { (crate::langue::t("Tous ", "All ")) } (crate::langue::t("mes sites", "my sites")) } }
}

pub fn mes_sites(courant: &str) -> Markup {
    html! {
        section.mes-sites #mes-sites aria-labelledby="mes-sites-titre" {
            div.mes-sites-tete {
                span.kicker { (crate::langue::t("A/P — mes sites", "A/P — my sites")) }
                h2 #mes-sites-titre { (crate::langue::t("Mes sites", "My sites")) span.point { "." } }
                p.mes-sites-serif { (crate::langue::t("tout ce que j'ai construit, au même endroit.", "everything I've built, in one place.")) }
            }
            ol.mes-sites-liste {
                @for (i, (url, nom, phrase, nom_en, phrase_en)) in SITES.iter().enumerate() {
                    li {
                        @if *url == courant {
                            span aria-current="page" { span.n { (format!("{:02}", i + 1)) } b { (crate::langue::t(nom, nom_en)) } span { (crate::langue::t(phrase, phrase_en)) } em { (crate::langue::t("vous êtes ici", "you are here")) } }
                        } @else {
                            a href=(crate::langue::site(url)) { span.n { (format!("{:02}", i + 1)) } b { (crate::langue::t(nom, nom_en)) } span { (crate::langue::t(phrase, phrase_en)) } }
                        }
                    }
                }
            }
        }
    }
}
