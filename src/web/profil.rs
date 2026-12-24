//! Tableau de bord d'un profil (total ou une année), page d'attente, comparaison et pages d'erreur.

use super::composants::*;
use super::graphiques::{barres, chaleur, horizontales};
use super::layout::{message, page, Page};
use crate::model::{Annee, Depot, EtatCollecte, Profil};
use crate::stats::calendrier::{nom_jour, nom_mois};
use crate::stats::{self, Comparaison, Donnees, Periode, Tableau};
use chrono::Datelike;
use chrono_tz::Europe::Paris;
use maud::{html, Markup};

pub fn aujourdhui() -> chrono::NaiveDate {
    chrono::Utc::now().with_timezone(&Paris).date_naive()
}

/// Année mise en avant : l'année en cours si elle a des contributions, sinon la plus récente.
pub fn annee_par_defaut(annees: &[Annee]) -> Option<i32> {
    let courante = aujourdhui().year();
    if annees.iter().any(|a| a.annee == courante && a.contributions() > 0) {
        return Some(courante);
    }
    annees.iter().rev().find(|a| a.contributions() > 0).or(annees.last()).map(|a| a.annee)
}

fn chiffre(valeur: impl Into<String>, libelle: &str, detail: Option<String>) -> Markup {
    let v = valeur.into();
    let mot = v.chars().any(|c| c.is_alphabetic());
    html! { div.chiffre { b class=[mot.then_some("mot")] { (v) } span { (libelle) } @if let Some(d) = detail { small { (d) } } } }
}

fn feuille(id: &str, fond: &str, kicker: &str, numero: &str, titre: Markup, phrase: &str, contenu: Markup) -> Markup {
    html! {
        section class={"sheet " (fond)} id=(id) {
            div.section-top { span.kicker { (kicker) } span.index-mark { (numero) } }
            div.title-row { h2.heading { (titre) span.point { "." } } p { (phrase) } }
            (contenu)
        }
    }
}

pub fn libelle_etat(e: &EtatCollecte, position: Option<u32>) -> String {
    match e {
        EtatCollecte::Jamais | EtatCollecte::EnFile => match position {
            Some(0) | None => (crate::langue::t("Collecte en préparation…", "Getting ready to collect…")).into(),
            Some(1) => (crate::langue::t("Tu es le prochain dans la file d'attente.", "You're next in the queue.")).into(),
            Some(n) => if crate::langue::en() { format!("{n} profiles to process before yours.") } else { format!("{n} profils à traiter avant le tien.") },
        },
        EtatCollecte::Rapide => (crate::langue::t("Lecture du profil, des calendriers de contributions et des dépôts…", "Reading the profile, contribution calendars and repositories…")).into(),
        EtatCollecte::Detail { faits, total } => if crate::langue::en() { format!("Details: commit times, collaborators and pull requests ({faits} of {total})…") } else { format!("Détail : heures des commits, collaborateurs et pull requests ({faits} sur {total})…") },
        EtatCollecte::Pause { reprise } => if crate::langue::en() { format!("GitHub API quota almost used up: collection resumes around {} (Paris time).", reprise.with_timezone(&Paris).format("%H h %M")) } else { format!("Quota de l'API GitHub presque épuisé : la collecte reprend vers {} (heure de Paris).", reprise.with_timezone(&Paris).format("%H h %M")) },
        EtatCollecte::Pret => (crate::langue::t("À jour.", "Up to date.")).into(),
        EtatCollecte::Echec(_) => (crate::langue::t("GitHub n'a pas répondu ; nouvel essai automatique dans une heure. Les données déjà récupérées restent affichées.", "GitHub did not respond; it will retry automatically in an hour. Data already collected stays visible.")).into(),
        EtatCollecte::Introuvable => (crate::langue::t("Aucun compte GitHub à ce nom.", "No GitHub account with that name.")).into(),
        EtatCollecte::Organisation => (crate::langue::t("C'est une organisation, pas un développeur.", "This is an organisation, not a developer.")).into(),
    }
}

pub fn en_cours(e: &EtatCollecte) -> bool {
    matches!(e, EtatCollecte::Jamais | EtatCollecte::EnFile | EtatCollecte::Rapide | EtatCollecte::Detail { .. } | EtatCollecte::Pause { .. })
}

fn bandeau(p: &Profil, position: Option<u32>) -> Markup {
    html! {
        @if en_cours(&p.etat) {
            div.bandeau #bandeau data-etat=(p.login) role="status" {
                span.voile-anim aria-hidden="true" { "</>" }
                span #bandeau-texte { (libelle_etat(&p.etat, position)) }
            }
        } @else if let EtatCollecte::Echec(_) = p.etat {
            div.bandeau.erreur role="status" { (libelle_etat(&p.etat, position)) }
        }
    }
}

fn initiales(p: &Profil) -> String {
    p.affiche().chars().filter(|c| c.is_alphanumeric()).take(2).collect::<String>().to_uppercase()
}

fn portrait(p: &Profil) -> Markup {
    html! {
        @if let Some(a) = p.avatar.as_deref().filter(|a| a.starts_with("https://avatars.githubusercontent.com/")) {
            img.portrait.photo src=(a) alt={ (crate::langue::t("Avatar de ", "Avatar of ")) (p.login) } width="460" height="460";
        } @else {
            div.portrait.initiales aria-hidden="true" { (initiales(p)) }
        }
    }
}

pub fn page_attente(p: &Profil, position: Option<u32>) -> String {
    page(
        Page { titre: (crate::langue::t("Collecte en cours — DevStats", "Collecting — DevStats")), description: "DevStats lit ton activité publique sur GitHub.", chemin: "/", noindex: true, scripts: &["js/profil.js"], ..Default::default() },
        html! {
            section.sheet.attente {
                div.section-top { span.kicker { "@" (p.login) } span.index-mark { "⏳" } }
                div.message {
                    h1.heading { (p.affiche()) }
                    p { (crate::langue::t("DevStats interroge l'API GitHub, poliment. Tes premiers chiffres arrivent en quelques secondes ; le détail (heures des commits, collaborateurs) peut prendre une ou deux minutes si tu as beaucoup de dépôts.", "DevStats is politely querying the GitHub API. Your first numbers arrive within seconds; the details (commit times, collaborators) can take a minute or two if you have many repositories.")) }
                    (bandeau(p, position))
                    noscript { p { (crate::langue::t("Recharge la page dans quelques instants.", "Reload the page in a few moments.")) } }
                }
            }
        },
    )
}

pub fn page_message(titre_page: &str, titre: &str, texte: Markup) -> String {
    message(titre_page, titre, html! { (texte) p { a.bouton href=(crate::langue::lien("/")) { (crate::langue::t("Nouvelle recherche", "New search")) } } })
}

fn lien_depot(nom: &str) -> Markup {
    html! { a href={ "https://github.com/" (nom) } target="_blank" rel="noopener" { (nom) } }
}

fn ligne_depot(d: &Depot) -> Markup {
    let typ = if d.archive { "archive" } else if d.fork { "fork" } else { "source" };
    html! {
        a.ligne href={ "https://github.com/" (d.nom_complet) } target="_blank" rel="noopener" data-langage=(d.langage.as_deref().unwrap_or("")) data-type=(typ) {
            span.ligne-place { "★ " (milliers(d.etoiles as u64)) }
            span.ligne-corps {
                b { (d.nom()) }
                small {
                    @if let Some(x) = &d.description { (x) " · " }
                    (crate::langue::t("créé en ", "created in ")) (d.cree_le.year())
                    @if d.forks > 0 { " · " (pluriel(d.forks, "fork", "forks")) }
                    @if d.commits_total > 0 { " · " (pluriel(d.commits_total, "commit", "commits")) }
                }
            }
            span class={"ligne-niveau " (typ)} { (d.langage.as_deref().unwrap_or("—")) }
            span.ligne-sur { @if d.archive { (crate::langue::t("archivé", "archived")) } @else if d.fork { "fork" } }
        }
    }
}

pub fn page_profil(p: &Profil, d: &Donnees, periode: Periode, position: Option<u32>) -> String {
    let t = stats::tableau(d, periode);
    let g = &t.generales;
    let base = format!("{}/u/{}", crate::langue::p(), p.login);
    let nom = p.affiche();
    let defaut = annee_par_defaut(d.annees);
    let annee_vue = match periode { Periode::Annee(a) => Some(a), Periode::Total => defaut };
    let titre_page = match periode { Periode::Annee(a) => format!("{nom} — {a} — DevStats"), Periode::Total => format!("{nom} (@{}) — DevStats", p.login) };
    let cle_wrapped = defaut.map(|a| a.to_string());
    let corps = html! {
        section.sheet.cover.profil-cover {
            div.cover-left {
                div.cover-issue { span { "@" (p.login) } span.slash {} span { @match periode { Periode::Annee(a) => { (crate::langue::t("Année ", "Year ")) (a) }, Periode::Total => (crate::langue::t("Depuis le début", "All time")) } } }
                div class={ "cover-title" (classe_nom(nom)) } {
                    h1 { span { (nom) } }
                    span.turn { (t.archetype.titre().to_lowercase()) }
                }
                div.cover-desc {
                    span.star { "✳" }
                    div {
                        p {
                            b { (t.archetype.phrase()) }
                            br;
                            (pluriel(g.contributions, "contribution", "contributions")) " · " (pluriel(g.depots_publics, crate::langue::t("dépôt public", "public repository"), crate::langue::t("dépôts publics", "public repositories"))) " · " (pluriel(g.etoiles, crate::langue::t("étoile", "star"), crate::langue::t("étoiles", "stars")))
                            @if let Some(c) = p.cree_le { (crate::langue::t(" · sur GitHub depuis ", " · on GitHub since ")) (c.year()) }
                        }
                        (bandeau(p, position))
                        div.actions {
                            @if let Some(a) = &cle_wrapped { a.bouton href={ (base) "/wrapped/" (a) } { (crate::langue::t("Mon Wrapped ", "My Wrapped ")) (a) } }
                            a.bouton.secondaire href={ (base) "/wrapped/total" } { (crate::langue::t("Wrapped depuis le début", "All-time Wrapped")) }
                            a.bouton.secondaire href={ "https://github.com/" (p.login) } target="_blank" rel="noopener" { (crate::langue::t("Profil GitHub", "GitHub profile")) }
                        }
                    }
                }
            }
            div.cover-right {
                (portrait(p))
                div.pastille { b { (milliers(g.serie as u64)) } span { (crate::langue::t("jours de série", "day streak")) } }
            }
        }
        nav.saisons aria-label=(crate::langue::t("Années", "Years")) {
            a href=(base) aria-current=[(periode == Periode::Total).then_some("page")] { "Total" }
            @for a in d.annees.iter().rev() { a href={ (base) "/annee/" (a.annee) } aria-current=[(periode == Periode::Annee(a.annee)).then_some("page")] { (a.annee) } }
            @if d.annees.len() > 1 { a href={ (base) "/comparer" } { (crate::langue::t("Comparer", "Compare")) } }
            @if !en_cours(&p.etat) {
                form.maj method="post" action={ (base) "/maj" } { button.lien type="submit" { (crate::langue::t("↻ Mettre à jour", "↻ Update")) } }
            }
        }
        (generales(&t, d, annee_vue, periode))
        (habitudes(&t))
        (langages(&t, periode))
        (depots(&t))
        (collaborations(&t, p))
        (records(&t))
        (progression(&t, &base))
    };
    page(
        Page {
            titre: &titre_page,
            description: &(if crate::langue::en() { format!("{nom}'s GitHub activity: {} contributions, {} repositories, {} stars.", g.contributions, g.depots_publics, g.etoiles) } else { format!("L'activité GitHub de {nom} : {} contributions, {} dépôts, {} étoiles.", g.contributions, g.depots_publics, g.etoiles) }),
            chemin: &match periode { Periode::Annee(a) => format!("{base}/annee/{a}"), Periode::Total => base.clone() },
            noindex: true,
            scripts: &["js/profil.js"],
            og_image: cle_wrapped.map(|a| format!("{base}/story/{a}.png")),
            jsonld: None,
        },
        corps,
    )
}

fn generales(t: &Tableau, d: &Donnees, annee_vue: Option<i32>, periode: Periode) -> Markup {
    let g = &t.generales;
    feuille("generales", "fond-papier", crate::langue::t("Statistiques générales", "Overview"), "01", html! { (crate::langue::t("En chiffres", "In numbers")) }, crate::langue::t("L'essentiel de ton activité publique.", "The essentials of your public activity."), html! {
        div.chiffres {
            (chiffre(milliers(g.contributions as u64), "Contributions", (g.privees > 0).then(|| if crate::langue::en() { format!("including {} private", milliers(g.privees as u64)) } else { format!("dont {}", pluriel(g.privees, "privée", "privées")) })))
            (chiffre(milliers(g.commits as u64), "Commits", None))
            @match (g.prs_ouvertes, g.prs_fusionnees) {
                (Some(o), Some(f)) => (chiffre(milliers((o + f) as u64), "Pull requests", Some(if crate::langue::en() { format!("{} merged · {} still open", milliers(f as u64), milliers(o as u64)) } else { format!("{} fusionnées · {} encore ouvertes", milliers(f as u64), milliers(o as u64)) }))),
                _ => (chiffre(milliers(g.prs as u64), "Pull requests", None)),
            }
            (chiffre(milliers(g.issues as u64), "Issues", None))
            (chiffre(milliers(g.revues as u64), crate::langue::t("Revues de code", "Code reviews"), None))
            (chiffre(milliers(g.depots_publics as u64), crate::langue::t("Dépôts publics", "Public repositories"), None))
            (chiffre(milliers(g.contribue_a as u64), crate::langue::t("Dépôts contribués", "Repositories contributed to"), Some(if crate::langue::en() { format!("including {} from other developers", g.projets_externes) } else { format!("dont {} d'autres développeurs", g.projets_externes) })))
            (chiffre(milliers(g.etoiles as u64), crate::langue::t("Étoiles reçues", "Stars received"), None))
            (chiffre(milliers(g.forks as u64), crate::langue::t("Forks de tes dépôts", "Forks of your repositories"), None))
            (chiffre(milliers(g.jours_actifs as u64), crate::langue::t("Jours actifs", "Active days"), None))
            (chiffre(milliers(g.serie as u64), crate::langue::t("Jours de plus longue série", "Longest streak (days)"), g.serie_bornes.map(|(a, b)| dates(a, b))))
            (chiffre(decimal(g.moyenne_jour, 1), crate::langue::t("Contributions par jour", "Contributions per day"), Some((crate::langue::t("en moyenne", "on average")).into())))
            @if periode == Periode::Total { @if let Some((a, n)) = g.annee_record { (chiffre(a.to_string(), crate::langue::t("Année la plus productive", "Most productive year"), Some(pluriel(n, "contribution", "contributions")))) } }
        }
        @if let Some(a) = annee_vue {
            @if let Some(x) = d.annees.iter().find(|x| x.annee == a) {
                h3 { "Contributions " (a) }
                (chaleur(&x.jours, a))
            }
        }
        p.source { (crate::langue::t("Les contributions sont celles du calendrier GitHub : commits, pull requests, issues et revues. Les contributions privées ne comptent que si le développeur a choisi de les montrer.", "Contributions are those of the GitHub calendar: commits, pull requests, issues and reviews. Private contributions only count if the developer chose to show them.")) }
    })
}

fn habitudes(t: &Tableau) -> Markup {
    let h = &t.habitudes;
    let entier = |v: f64| format!("{}", v.round() as i64);
    let jours: Vec<String> = [(crate::langue::t("lun.", "Mon")), (crate::langue::t("mar.", "Tue")), (crate::langue::t("mer.", "Wed")), (crate::langue::t("jeu.", "Thu")), (crate::langue::t("ven.", "Fri")), (crate::langue::t("sam.", "Sat")), (crate::langue::t("dim.", "Sun"))].map(String::from).to_vec();
    let mois: Vec<String> = (1..=12).map(|m| mois(m).to_string()).collect();
    feuille("habitudes", "fond-menthe", crate::langue::t("Habitudes", "Habits"), "02", html! { (crate::langue::t("Quand tu codes", "When you code")) }, crate::langue::t("Tes jours, tes heures et tes mois préférés.", "Your favourite days, hours and months."), html! {
        div.chiffres {
            (chiffre(h.jour_favori.map(nom_jour).unwrap_or("—").to_string(), crate::langue::t("Jour favori", "Favourite day"), None))
            (chiffre(h.heure_favorite.map(|x| if crate::langue::en() { format!("≈ {x}:00") } else { format!("≈ {x} h") }).unwrap_or("—".into()), crate::langue::t("Heure favorite", "Favourite hour"), Some(if h.heures.is_some() { if crate::langue::en() { format!("based on {} (Paris time)", pluriel(h.commits_dates, "commit", "commits")) } else { format!("d'après {} (heure de Paris)", pluriel(h.commits_dates, "commit", "commits")) } } else { (crate::langue::t("calcul en cours", "calculating")).into() })))
            (chiffre(h.mois_record.map(|(a, m, _)| format!("{} {a}", nom_mois(m))).unwrap_or("—".into()), crate::langue::t("Mois le plus actif", "Most active month"), h.mois_record.map(|(_, _, n)| pluriel(n, "contribution", "contributions"))))
            (chiffre(pct(Some(h.weekend.1)), crate::langue::t("Le week-end", "At weekends"), Some(pluriel(h.weekend.0, "contribution", "contributions"))))
            (chiffre(h.plus_grosse_journee.map(|(_, n)| milliers(n as u64)).unwrap_or("—".into()), crate::langue::t("Plus grosse journée", "Biggest day"), h.plus_grosse_journee.map(|(j, _)| dates(j, j))))
        }
        div.deux {
            div { h3 { (crate::langue::t("Par jour de la semaine", "By day of the week")) } (barres(crate::langue::t("Contributions par jour de la semaine", "Contributions by day of the week"), &jours, &[("Contributions", h.par_jour.iter().map(|x| *x as f64).collect())], &entier)) }
            div { h3 { (crate::langue::t("Par mois", "By month")) } (barres(crate::langue::t("Contributions par mois", "Contributions by month"), &mois, &[("Contributions", h.par_mois.iter().map(|x| *x as f64).collect())], &entier)) }
        }
        @if let Some(heures) = &h.heures {
            @if h.commits_dates > 0 {
                h3 { (crate::langue::t("Par heure (≈, heure de Paris)", "By hour (≈, Paris time)")) }
                (barres(crate::langue::t("Commits par heure", "Commits by hour"), &(0..24).map(|x| x.to_string()).collect::<Vec<_>>(), &[("Commits", heures.iter().map(|x| *x as f64).collect())], &entier))
                p.source { (crate::langue::t("GitHub donne l'heure des commits sans le fuseau du développeur : elle est affichée en heure de Paris. Calculé sur les commits des dépôts où tu es le plus actif.", "GitHub gives commit times without the developer's time zone: they are shown in Paris time. Calculated on the commits of the repositories where you are most active.")) }
            }
        }
    })
}

fn langages(t: &Tableau, periode: Periode) -> Markup {
    let l = &t.langages;
    feuille(crate::langue::t("langages", "languages"), "fond-papier", crate::langue::t("Langages", "Languages"), "03", html! { (pluriel(l.nb, crate::langue::t("langage", "language"), crate::langue::t("langages", "languages"))) }, crate::langue::t("Ce que tu écris, et comment ça évolue.", "What you write, and how it changes."), html! {
        div.chiffres {
            (chiffre(l.favori.clone().unwrap_or("—".into()), crate::langue::t("Langage favori", "Favourite language"), None))
            (chiffre(l.nb.to_string(), crate::langue::t("Langages utilisés", "Languages used"), None))
            @if !l.decouverts.is_empty() { (chiffre(l.decouverts.join(", "), crate::langue::t("Découverts récemment", "Recently discovered"), None)) }
        }
        div.deux {
            div {
                h3 { (crate::langue::t("Répartition dans tes dépôts", "Breakdown in your repositories")) }
                @if l.repartition.is_empty() { p.discret { (crate::langue::t("Aucun code dans tes dépôts publics.", "No code in your public repositories.")) } }
                @else { (horizontales(&l.repartition.iter().take(10).map(|(n, v)| (n.clone(), *v, pct(Some(*v)))).collect::<Vec<_>>())) }
                p.source { (crate::langue::t("En volume de code, dépôts possédés hors forks.", "By code volume, owned repositories excluding forks.")) }
            }
            div {
                h3 { (crate::langue::t("Langage principal par année", "Main language by year")) }
                div.tableau-defile {
                    table.donnees {
                        thead { tr { th { (crate::langue::t("Année", "Year")) } th { (crate::langue::t("Langage", "Language")) } th { "Commits" } } }
                        tbody {
                            @for (a, ls) in l.par_annee.iter().rev().filter(|(a, _)| periode.contient(*a)) {
                                tr { th { (a) } @if let Some((n, c)) = ls.first() { td { (n) } td { (milliers(*c as u64)) } } @else { td { "—" } td { "—" } } }
                            }
                        }
                    }
                }
            }
        }
    })
}

fn depots(t: &Tableau) -> Markup {
    let x = &t.depots;
    let langages: Vec<&String> = x.par_langage.iter().map(|l| &l.0).collect();
    let mise_en_avant = |titre: &str, d: &Option<Depot>, detail: &dyn Fn(&Depot) -> String| -> Markup {
        html! { @if let Some(d) = d { div.gros { span.kicker { (titre) } span.place { a href={ "https://github.com/" (d.nom_complet) } target="_blank" rel="noopener" { (d.nom()) } } span { (detail(d)) } } } }
    };
    feuille("depots", "fond-brume", crate::langue::t("Dépôts", "Repositories"), "04", html! { (pluriel(x.liste.len() as u64, crate::langue::t("dépôt", "repository"), crate::langue::t("dépôts", "repositories"))) }, crate::langue::t("Tes projets publics, du plus étoilé au plus discret.", "Your public projects, from the most starred to the quietest."), html! {
        div.deux.quatre {
            (mise_en_avant(crate::langue::t("Le plus étoilé", "Most starred"), &x.plus_etoile, &|d| pluriel(d.etoiles, crate::langue::t("étoile", "star"), crate::langue::t("étoiles", "stars"))))
            (mise_en_avant(crate::langue::t("Le plus forké", "Most forked"), &x.plus_forke, &|d| pluriel(d.forks, "fork", "forks")))
            (mise_en_avant(crate::langue::t("Le plus de commits", "Most commits"), &x.plus_contribue, &|d| pluriel(d.commits_total, "commit", "commits")))
            (mise_en_avant(crate::langue::t("Le premier", "The first"), &x.premier, &|d| if crate::langue::en() { format!("created in {}", d.cree_le.year()) } else { format!("créé en {}", d.cree_le.year()) }))
        }
        div.chiffres {
            @if let Some((n, c)) = &x.plus_actif { (chiffre(n.split('/').nth(1).unwrap_or(n).to_string(), crate::langue::t("Le plus actif sur la période", "Most active in the period"), Some(pluriel(*c, "commit", "commits")))) }
            (chiffre(x.crees.to_string(), crate::langue::t("Créés sur la période", "Created in the period"), None))
            (chiffre(x.archives.to_string(), crate::langue::t("Archivés", "Archived"), None))
            (chiffre(x.forks_possedes.to_string(), "Forks", None))
        }
        @if !x.par_langage.is_empty() {
            h3 { (crate::langue::t("Par langage", "By language")) }
            (horizontales(&x.par_langage.iter().take(10).map(|(n, c)| (n.clone(), *c as f64, c.to_string())).collect::<Vec<_>>()))
        }
        h3 #liste { (crate::langue::t("Tous tes dépôts", "All your repositories")) }
        form.filtres hidden {
            label { (crate::langue::t("Langage ", "Language ")) select name="langage" { option value="" { (crate::langue::t("Tous", "All")) } @for l in &langages { option value=(l) { (l) } } } }
            label { "Type " select name="type" { option value="" { (crate::langue::t("Tous", "All")) } option value="source" { (crate::langue::t("Sources", "Sources")) } option value="fork" { "Forks" } option value="archive" { (crate::langue::t("Archivés", "Archived")) } } }
            output name="compte" {}
        }
        div.liste #liste-depots { @for d in &x.liste { (ligne_depot(d)) } }
    })
}

fn collaborations(t: &Tableau, p: &Profil) -> Markup {
    feuille("collaborations", "fond-jaune", crate::langue::t("Collaborations", "Collaborations"), "05", html! { (crate::langue::t("En équipe", "Teamwork")) }, crate::langue::t("Les projets que tu partages avec d'autres.", "The projects you share with others."), html! {
        @match &t.collab {
            None => {
                @if en_cours(&p.etat) { p.lire { (crate::langue::t("Calcul en cours : DevStats parcourt les contributeurs de tes dépôts…", "Calculating: DevStats is going through your repositories' contributors…")) } }
                @else { p.lire { (crate::langue::t("Pas encore disponible : lance une mise à jour.", "Not available yet: start an update.")) } }
            }
            Some(c) => {
                div.chiffres {
                    (chiffre(format!("≈ {}", milliers(c.nb as u64)), crate::langue::t("Collaborateurs", "Collaborators"), Some((crate::langue::t("contributeurs des dépôts où tu as commité", "contributors to repositories you committed to")).into())))
                    (chiffre(milliers(c.prs_externes as u64), crate::langue::t("PR fusionnées ailleurs", "PRs merged elsewhere"), Some((crate::langue::t("dans les dépôts d'autres développeurs", "in other developers' repositories")).into())))
                    (chiffre(milliers(c.projets_externes.len() as u64), crate::langue::t("Projets externes", "External projects"), None))
                }
                div.deux {
                    @if let Some(f) = &c.frequent {
                        div.gros {
                            span.kicker { (crate::langue::t("Collaborateur le plus fréquent", "Most frequent collaborator")) }
                            span.place { a href={ "https://github.com/" (f.login) } target="_blank" rel="noopener" { "@" (f.login) } }
                            span { (pluriel(f.depots, crate::langue::t("dépôt", "repository"), crate::langue::t("dépôts", "repositories"))) (crate::langue::t(" en commun", " in common")) }
                        }
                    }
                    @if !c.projets_externes.is_empty() || !c.depots_prs_externes.is_empty() {
                        div {
                            h3 { (crate::langue::t("Dans les dépôts des autres", "In other people's repositories")) }
                            ul.top-liste {
                                @for n in c.projets_externes.iter().chain(c.depots_prs_externes.iter().filter(|x| !c.projets_externes.contains(x))).take(15) { li { (lien_depot(n)) } }
                            }
                        }
                    }
                }
                p.source { (crate::langue::t("Le nombre de collaborateurs est une estimation (dépôts les plus actifs seulement, bots exclus).", "The number of collaborators is an estimate (most active repositories only, bots excluded).")) }
            }
        }
    })
}

fn records(t: &Tableau) -> Markup {
    let g = &t.generales;
    let h = &t.habitudes;
    feuille("records", "fond-papier", crate::langue::t("Records personnels", "Personal records"), "06", html! { (crate::langue::t("Tes records", "Your records")) }, crate::langue::t("Les chiffres dont tu peux être fier.", "The numbers you can be proud of."), html! {
        div.chiffres {
            (chiffre(milliers(g.serie as u64), crate::langue::t("Jours d'affilée", "Days in a row"), g.serie_bornes.map(|(a, b)| dates(a, b))))
            @if let Some((j, n)) = h.plus_grosse_journee { (chiffre(milliers(n as u64), crate::langue::t("Contributions en une journée", "Contributions in one day"), Some(dates(j, j)))) }
            @if let Some((a, m, n)) = h.mois_record { (chiffre(milliers(n as u64), crate::langue::t("Contributions en un mois", "Contributions in one month"), Some(format!("{} {a}", nom_mois(m))))) }
            @if let Some((a, n)) = g.annee_record { (chiffre(milliers(n as u64), crate::langue::t("Contributions en une année", "Contributions in one year"), Some(a.to_string()))) }
            @if let Some(d) = &t.depots.plus_etoile { (chiffre(milliers(d.etoiles as u64), crate::langue::t("Étoiles sur un dépôt", "Stars on one repository"), Some(d.nom().to_string()))) }
            @if let Some((n, c)) = &t.depots.plus_actif { (chiffre(milliers(*c as u64), crate::langue::t("Commits dans un seul dépôt", "Commits in a single repository"), Some(n.split('/').nth(1).unwrap_or(n).to_string()))) }
        }
    })
}

fn progression(t: &Tableau, base: &str) -> Markup {
    let s = &t.progression.annees;
    let et: Vec<String> = s.iter().map(|x| x.annee.to_string()).collect();
    let entier = |v: f64| format!("{}", v.round() as i64);
    feuille("progression", "fond-papier", crate::langue::t("Progression", "Progress"), "07", html! { (crate::langue::t("Année après année", "Year after year")) }, crate::langue::t("Ton évolution depuis ton arrivée sur GitHub.", "How you've grown since joining GitHub."), html! {
        @if s.is_empty() { p.discret { (crate::langue::t("Pas encore d'année d'activité.", "No year of activity yet.")) } }
        @else {
            @if let Some((c, pr)) = t.progression.a_date {
                p.lire { (crate::langue::t("Cette année à date : ", "This year to date: ")) b { (pluriel(c, "contribution", "contributions")) } (crate::langue::t(", contre ", ", against ")) (milliers(pr as u64)) (crate::langue::t(" à la même date l'an dernier", " at the same date last year")) @if pr > 0 { " (" (signe((c as f64 - pr as f64) / pr as f64 * 100.0)) ")" } "." }
            }
            div.deux {
                div { h3 { (crate::langue::t("Contributions par année", "Contributions by year")) } (barres(crate::langue::t("Contributions par année", "Contributions by year"), &et, &[("Contributions", s.iter().map(|x| x.contributions as f64).collect())], &entier)) }
                div { h3 { (crate::langue::t("Dépôts possédés (cumul)", "Owned repositories (cumulative)")) } (barres(crate::langue::t("Dépôts possédés à la fin de chaque année", "Owned repositories at the end of each year"), &et, &[((crate::langue::t("Dépôts", "Repositories")), t.progression.depots_cumules.iter().map(|x| x.1 as f64).collect())], &entier)) }
            }
            h3 { (crate::langue::t("Comparaison des années", "Year comparison")) }
            div.tableau-defile {
                table.donnees {
                    thead { tr { th { (crate::langue::t("Année", "Year")) } th { "Contributions" } th { (crate::langue::t("Évolution", "Change")) } th { "Commits" } th { "PR" } th { (crate::langue::t("Jours actifs", "Active days")) } th { (crate::langue::t("Série", "Streak")) } th { (crate::langue::t("Langage", "Language")) } } }
                    tbody {
                        @for (x, (_, evo)) in s.iter().zip(t.progression.evolution.iter()).rev() {
                            tr class=[(Some(x.annee) == t.generales.annee_record.map(|r| r.0)).then_some("meilleure")] {
                                th { a href={ (base) "/annee/" (x.annee) } { (x.annee) } }
                                td { (milliers(x.contributions as u64)) } td { (evo.map(signe).unwrap_or("—".into())) } td { (milliers(x.commits as u64)) } td { (x.prs) } td { (x.jours_actifs) } td { (x.serie) } td { (x.langage.as_deref().unwrap_or("—")) }
                            }
                        }
                    }
                }
            }
            @if s.len() > 1 { p { a.bouton.secondaire href={ (base) "/comparer" } { (crate::langue::t("Comparer deux années", "Compare two years")) } } }
        }
    })
}

/// +12 % / −8 %.
pub fn signe(x: f64) -> String {
    let r = x.round() as i64;
    if r > 0 { format!("+{r} %") } else if r < 0 { format!("−{} %", -r) } else { "=".into() }
}

pub fn page_comparer(p: &Profil, annees: &[i32], c: Option<&Comparaison>) -> String {
    let base = format!("{}/u/{}", crate::langue::p(), p.login);
    let lignes = |c: &Comparaison| -> Vec<(&'static str, String, String, Option<f64>)> {
        let n = |x: u32| milliers(x as u64);
        let evo = |a: u32, b: u32| (a > 0).then(|| (b as f64 - a as f64) / a as f64 * 100.0);
        let (a, b) = (&c.a, &c.b);
        vec![
            ("Contributions", n(a.contributions), n(b.contributions), c.progression_contributions),
            ("Commits", n(a.commits), n(b.commits), evo(a.commits, b.commits)),
            ("Pull requests", n(a.prs), n(b.prs), evo(a.prs, b.prs)),
            ("Issues", n(a.issues), n(b.issues), evo(a.issues, b.issues)),
            ((crate::langue::t("Jours actifs", "Active days")), n(a.jours_actifs), n(b.jours_actifs), evo(a.jours_actifs, b.jours_actifs)),
            ((crate::langue::t("Plus longue série", "Longest streak")), n(a.serie), n(b.serie), evo(a.serie, b.serie)),
            ((crate::langue::t("Plus grosse journée", "Biggest day")), n(a.plus_grosse_journee), n(b.plus_grosse_journee), evo(a.plus_grosse_journee, b.plus_grosse_journee)),
            ((crate::langue::t("Dépôts créés", "Repositories created")), n(a.depots_crees), n(b.depots_crees), evo(a.depots_crees, b.depots_crees)),
            ((crate::langue::t("Langage principal", "Main language")), a.langage.clone().unwrap_or("—".into()), b.langage.clone().unwrap_or("—".into()), None),
        ]
    };
    page(
        Page { titre: &(if crate::langue::en() { format!("{} — compare two years — DevStats", p.affiche()) } else { format!("{} — comparer deux années — DevStats", p.affiche()) }), description: (crate::langue::t("Comparaison de deux années d'activité GitHub.", "Comparison of two years of GitHub activity.")), chemin: &format!("{base}/comparer"), noindex: true, ..Default::default() },
        html! {
            section.sheet {
                div.section-top { span.kicker { "@" (p.login) } span.index-mark { "⇄" } }
                div.title-row { h1.heading { (crate::langue::t("Comparer", "Compare")) span.point { "." } } p { (crate::langue::t("Deux années côte à côte. ", "Two years side by side. ")) a href=(base) { (crate::langue::t("Retour au profil", "Back to the profile")) } } }
                @if annees.len() < 2 {
                    p.lire { (crate::langue::t("Il faut au moins deux années d'activité pour comparer.", "At least two years of activity are needed to compare.")) }
                } @else if let Some(c) = c {
                    form.filtres method="get" {
                        label { (crate::langue::t("Année ", "Year ")) select name="a" { @for x in annees { option value=(x) selected[*x == c.a.annee] { (x) } } } }
                        label { (crate::langue::t("contre ", "against ")) select name="b" { @for x in annees { option value=(x) selected[*x == c.b.annee] { (x) } } } }
                        button.bouton type="submit" { (crate::langue::t("Comparer", "Compare")) }
                    }
                    div.tableau-defile {
                        table.donnees {
                            thead { tr { th {} th { (c.a.annee) } th { (c.b.annee) } th { (crate::langue::t("Évolution", "Change")) } } }
                            tbody { @for (l, a, b, e) in lignes(c) { tr { th { (l) } td { (a) } td { (b) } td { (e.map(signe).unwrap_or("—".into())) } } } }
                        }
                    }
                }
            }
        },
    )
}

/// Classes d'un nom trop long pour la taille normale du titre : « n16 » donne la largeur de son mot le plus large, en demi-tailles de police.
fn classe_nom(nom: &str) -> String {
    // largeurs mesurées des capitales de Space Grotesk, en centièmes de la taille de police
    let largeur = |mot: &str| {
        mot.trim_end().to_uppercase().chars().map(|c| match c { 'I' | '\'' => 18, '-' => 35, 'E' | 'F' | 'J' | 'L' | 'P' | 'S' | 'T' | 'Z' => 51, 'M' | 'W' => 81, _ => 59 }).sum::<usize>()
    };
    match nom.split_inclusive([' ', '-']).map(largeur).max() {
        Some(l) if l > 560 => format!(" nom-long n{}", l.div_ceil(50).min(30)),
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_nom_long_regle_la_taille_du_titre() {
        for court in ["Arthur Puechberty", "octocat", "Jean-Christophe Le Bihan", ""] {
            assert_eq!(classe_nom(court), "", "{court}");
        }
        assert_eq!(classe_nom("Marie-Christine De La Rochefoucauld-Montmorency"), " nom-long n16");
        assert_eq!(classe_nom("Anne Christodoulou"), " nom-long n15");
        assert_eq!(classe_nom(&"m".repeat(39)), " nom-long n30");
    }
}
