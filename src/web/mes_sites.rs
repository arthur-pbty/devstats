//! Bloc « Mes sites », commun aux sites d'arthurp.fr (référence : plan harmonisation-sites du dépôt portfolio).

use maud::{html, Markup};

/// (adresse, nom, phrase), dans l'ordre du bloc.
pub const SITES: [(&str, &str, &str); 9] = [
    ("https://arthurp.fr", "Le hub", "Le point de départ vers tout le reste."),
    ("https://portfolio.arthurp.fr", "Portfolio", "Qui je suis : la voile et l'informatique."),
    ("https://regates.arthurp.fr", "Régates", "Tous mes résultats de voile depuis 2018."),
    ("https://sailstats.arthurp.fr", "SailStats", "Le parcours en régate de chaque licencié FFVoile."),
    ("https://devstats.arthurp.fr", "DevStats", "L'activité GitHub de n'importe quel développeur."),
    ("https://homelab.arthurp.fr", "Homelab", "Le serveur que j'ai monté chez moi, en direct."),
    ("https://links.arthurp.fr", "Liens", "Tous mes réseaux sur une page."),
    ("https://contact.arthurp.fr", "Contact", "M'écrire, pour un projet ou un partenariat."),
    ("https://clock.arthurp.fr", "Clock", "Horloge, minuteur et réveil dans le navigateur."),
];

/// Bouton de la barre du haut qui descend vers le bloc.
pub fn bouton() -> Markup {
    html! { a.vers-mes-sites href="#mes-sites" { span.vms-tous { "Tous " } "mes sites" } }
}

pub fn mes_sites(courant: &str) -> Markup {
    html! {
        section.mes-sites #mes-sites aria-labelledby="mes-sites-titre" {
            div.mes-sites-tete {
                span.kicker { "A/P — mes sites" }
                h2 #mes-sites-titre { "Mes sites" span.point { "." } }
                p.mes-sites-serif { "tout ce que j'ai construit, au même endroit." }
            }
            ol.mes-sites-liste {
                @for (i, (url, nom, phrase)) in SITES.iter().enumerate() {
                    li {
                        @if *url == courant {
                            span aria-current="page" { span.n { (format!("{:02}", i + 1)) } b { (nom) } span { (phrase) } em { "vous êtes ici" } }
                        } @else {
                            a href=(url) { span.n { (format!("{:02}", i + 1)) } b { (nom) } span { (phrase) } }
                        }
                    }
                }
            }
        }
    }
}
