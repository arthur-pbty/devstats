//! Tableau de bord d'un profil (total ou une année), page d'attente, comparaison et pages d'erreur.

use super::composants::*;
use super::graphiques::{barres, chaleur, horizontales};
use super::layout::{message, page, Page};
use crate::model::{Annee, Depot, EtatCollecte, Profil};
use crate::stats::calendrier::{nom_jour, MOIS};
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
            Some(0) | None => "Collecte en préparation…".into(),
            Some(1) => "Tu es le prochain dans la file d'attente.".into(),
            Some(n) => format!("{n} profils à traiter avant le tien."),
        },
        EtatCollecte::Rapide => "Lecture du profil, des calendriers de contributions et des dépôts…".into(),
        EtatCollecte::Detail { faits, total } => format!("Détail : heures des commits, collaborateurs et pull requests ({faits} sur {total})…"),
        EtatCollecte::Pause { reprise } => format!("Quota de l'API GitHub presque épuisé : la collecte reprend vers {} (heure de Paris).", reprise.with_timezone(&Paris).format("%H h %M")),
        EtatCollecte::Pret => "À jour.".into(),
        EtatCollecte::Echec(_) => "GitHub n'a pas répondu ; nouvel essai automatique dans une heure. Les données déjà récupérées restent affichées.".into(),
        EtatCollecte::Introuvable => "Aucun compte GitHub à ce nom.".into(),
        EtatCollecte::Organisation => "C'est une organisation, pas un développeur.".into(),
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
            img.portrait.photo src=(a) alt={ "Avatar de " (p.login) } width="460" height="460";
        } @else {
            div.portrait.initiales aria-hidden="true" { (initiales(p)) }
        }
    }
}

pub fn page_attente(p: &Profil, position: Option<u32>) -> String {
    page(
        Page { titre: "Collecte en cours — DevStats", description: "DevStats lit ton activité publique sur GitHub.", chemin: "/", noindex: true, scripts: &["js/profil.js"], ..Default::default() },
        html! {
            section.sheet.attente {
                div.section-top { span.kicker { "@" (p.login) } span.index-mark { "⏳" } }
                div.message {
                    h1.heading { (p.affiche()) }
                    p { "DevStats interroge l'API GitHub, poliment. Tes premiers chiffres arrivent en quelques secondes ; le détail (heures des commits, collaborateurs) peut prendre une ou deux minutes si tu as beaucoup de dépôts." }
                    (bandeau(p, position))
                    noscript { p { "Recharge la page dans quelques instants." } }
                }
            }
        },
    )
}

pub fn page_message(titre_page: &str, titre: &str, texte: Markup) -> String {
    message(titre_page, titre, html! { (texte) p { a.bouton href="/" { "Nouvelle recherche" } } })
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
                    "créé en " (d.cree_le.year())
                    @if d.forks > 0 { " · " (pluriel(d.forks, "fork", "forks")) }
                    @if d.commits_total > 0 { " · " (pluriel(d.commits_total, "commit", "commits")) }
                }
            }
            span class={"ligne-niveau " (typ)} { (d.langage.as_deref().unwrap_or("—")) }
            span.ligne-sur { @if d.archive { "archivé" } @else if d.fork { "fork" } }
        }
    }
}

pub fn page_profil(p: &Profil, d: &Donnees, periode: Periode, position: Option<u32>) -> String {
    let t = stats::tableau(d, periode);
    let g = &t.generales;
    let base = format!("/u/{}", p.login);
    let nom = p.affiche();
    let defaut = annee_par_defaut(d.annees);
    let annee_vue = match periode { Periode::Annee(a) => Some(a), Periode::Total => defaut };
    let titre_page = match periode { Periode::Annee(a) => format!("{nom} — {a} — DevStats"), Periode::Total => format!("{nom} (@{}) — DevStats", p.login) };
    let cle_wrapped = defaut.map(|a| a.to_string());
    let corps = html! {
        section.sheet.cover.profil-cover {
            div.cover-left {
                div.cover-issue { span { "@" (p.login) } span.slash {} span { @match periode { Periode::Annee(a) => { "Année " (a) }, Periode::Total => "Depuis le début" } } }
                div.cover-title {
                    h1 { span { (nom) } }
                    span.turn { (t.archetype.titre().to_lowercase()) }
                }
                div.cover-desc {
                    span.star { "✳" }
                    div {
                        p {
                            b { (t.archetype.phrase()) }
                            br;
                            (pluriel(g.contributions, "contribution", "contributions")) " · " (pluriel(g.depots_publics, "dépôt public", "dépôts publics")) " · " (pluriel(g.etoiles, "étoile", "étoiles"))
                            @if let Some(c) = p.cree_le { " · sur GitHub depuis " (c.year()) }
                        }
                        (bandeau(p, position))
                        div.actions {
                            @if let Some(a) = &cle_wrapped { a.bouton href={ (base) "/wrapped/" (a) } { "Mon Wrapped " (a) } }
                            a.bouton.secondaire href={ (base) "/wrapped/total" } { "Wrapped depuis le début" }
                            a.bouton.secondaire href={ "https://github.com/" (p.login) } target="_blank" rel="noopener" { "Profil GitHub" }
                        }
                    }
                }
            }
            div.cover-right {
                (portrait(p))
                div.pastille { b { (milliers(g.serie as u64)) } span { "jours de série" } }
            }
        }
        nav.saisons aria-label="Années" {
            a href=(base) aria-current=[(periode == Periode::Total).then_some("page")] { "Total" }
            @for a in d.annees.iter().rev() { a href={ (base) "/annee/" (a.annee) } aria-current=[(periode == Periode::Annee(a.annee)).then_some("page")] { (a.annee) } }
            @if d.annees.len() > 1 { a href={ (base) "/comparer" } { "Comparer" } }
            @if !en_cours(&p.etat) {
                form.maj method="post" action={ (base) "/maj" } { button.lien type="submit" { "↻ Mettre à jour" } }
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
            description: &format!("L'activité GitHub de {nom} : {} contributions, {} dépôts, {} étoiles.", g.contributions, g.depots_publics, g.etoiles),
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
    feuille("generales", "fond-papier", "Statistiques générales", "01", html! { "En chiffres" }, "L'essentiel de ton activité publique.", html! {
        div.chiffres {
            (chiffre(milliers(g.contributions as u64), "Contributions", (g.privees > 0).then(|| format!("dont {} privées", milliers(g.privees as u64)))))
            (chiffre(milliers(g.commits as u64), "Commits", None))
            @match (g.prs_ouvertes, g.prs_fusionnees) {
                (Some(o), Some(f)) => (chiffre(milliers((o + f) as u64), "Pull requests", Some(format!("{} fusionnées · {} encore ouvertes", milliers(f as u64), milliers(o as u64))))),
                _ => (chiffre(milliers(g.prs as u64), "Pull requests", None)),
            }
            (chiffre(milliers(g.issues as u64), "Issues", None))
            (chiffre(milliers(g.revues as u64), "Revues de code", None))
            (chiffre(milliers(g.depots_publics as u64), "Dépôts publics", None))
            (chiffre(milliers(g.contribue_a as u64), "Dépôts contribués", Some(format!("dont {} d'autres développeurs", g.projets_externes))))
            (chiffre(milliers(g.etoiles as u64), "Étoiles reçues", None))
            (chiffre(milliers(g.forks as u64), "Forks de tes dépôts", None))
            (chiffre(milliers(g.jours_actifs as u64), "Jours actifs", None))
            (chiffre(milliers(g.serie as u64), "Jours de plus longue série", g.serie_bornes.map(|(a, b)| dates(a, b))))
            (chiffre(decimal(g.moyenne_jour, 1), "Contributions par jour", Some("en moyenne".into())))
            @if periode == Periode::Total { @if let Some((a, n)) = g.annee_record { (chiffre(a.to_string(), "Année la plus productive", Some(pluriel(n, "contribution", "contributions")))) } }
        }
        @if let Some(a) = annee_vue {
            @if let Some(x) = d.annees.iter().find(|x| x.annee == a) {
                h3 { "Contributions " (a) }
                (chaleur(&x.jours, a))
            }
        }
        p.source { "Les contributions sont celles du calendrier GitHub : commits, pull requests, issues et revues. Les contributions privées ne comptent que si le développeur a choisi de les montrer." }
    })
}

fn habitudes(t: &Tableau) -> Markup {
    let h = &t.habitudes;
    let entier = |v: f64| format!("{}", v.round() as i64);
    let jours: Vec<String> = ["lun.", "mar.", "mer.", "jeu.", "ven.", "sam.", "dim."].map(String::from).to_vec();
    let mois: Vec<String> = (1..=12).map(|m| mois(m).to_string()).collect();
    feuille("habitudes", "fond-menthe", "Habitudes", "02", html! { "Quand tu codes" }, "Tes jours, tes heures et tes mois préférés.", html! {
        div.chiffres {
            (chiffre(h.jour_favori.map(nom_jour).unwrap_or("—").to_string(), "Jour favori", None))
            (chiffre(h.heure_favorite.map(|x| format!("≈ {x} h")).unwrap_or("—".into()), "Heure favorite", Some(if h.heures.is_some() { format!("d'après {} (heure de Paris)", pluriel(h.commits_dates, "commit", "commits")) } else { "calcul en cours".into() })))
            (chiffre(h.mois_record.map(|(a, m, _)| format!("{} {a}", MOIS[(m - 1) as usize])).unwrap_or("—".into()), "Mois le plus actif", h.mois_record.map(|(_, _, n)| pluriel(n, "contribution", "contributions"))))
            (chiffre(pct(Some(h.weekend.1)), "Le week-end", Some(pluriel(h.weekend.0, "contribution", "contributions"))))
            (chiffre(h.plus_grosse_journee.map(|(_, n)| milliers(n as u64)).unwrap_or("—".into()), "Plus grosse journée", h.plus_grosse_journee.map(|(j, _)| dates(j, j))))
        }
        div.deux {
            div { h3 { "Par jour de la semaine" } (barres("Contributions par jour de la semaine", &jours, &[("Contributions", h.par_jour.iter().map(|x| *x as f64).collect())], &entier)) }
            div { h3 { "Par mois" } (barres("Contributions par mois", &mois, &[("Contributions", h.par_mois.iter().map(|x| *x as f64).collect())], &entier)) }
        }
        @if let Some(heures) = &h.heures {
            @if h.commits_dates > 0 {
                h3 { "Par heure (≈, heure de Paris)" }
                (barres("Commits par heure", &(0..24).map(|x| x.to_string()).collect::<Vec<_>>(), &[("Commits", heures.iter().map(|x| *x as f64).collect())], &entier))
                p.source { "GitHub donne l'heure des commits sans le fuseau du développeur : elle est affichée en heure de Paris. Calculé sur les commits des dépôts où tu es le plus actif." }
            }
        }
    })
}

fn langages(t: &Tableau, periode: Periode) -> Markup {
    let l = &t.langages;
    feuille("langages", "fond-papier", "Langages", "03", html! { (pluriel(l.nb, "langage", "langages")) }, "Ce que tu écris, et comment ça évolue.", html! {
        div.chiffres {
            (chiffre(l.favori.clone().unwrap_or("—".into()), "Langage favori", None))
            (chiffre(l.nb.to_string(), "Langages utilisés", None))
            @if !l.decouverts.is_empty() { (chiffre(l.decouverts.join(", "), "Découverts récemment", None)) }
        }
        div.deux {
            div {
                h3 { "Répartition dans tes dépôts" }
                @if l.repartition.is_empty() { p.discret { "Aucun code dans tes dépôts publics." } }
                @else { (horizontales(&l.repartition.iter().take(10).map(|(n, v)| (n.clone(), *v, pct(Some(*v)))).collect::<Vec<_>>())) }
                p.source { "En volume de code, dépôts possédés hors forks." }
            }
            div {
                h3 { "Langage principal par année" }
                table.donnees {
                    thead { tr { th { "Année" } th { "Langage" } th { "Commits" } } }
                    tbody {
                        @for (a, ls) in l.par_annee.iter().rev().filter(|(a, _)| periode.contient(*a)) {
                            tr { th { (a) } @if let Some((n, c)) = ls.first() { td { (n) } td { (milliers(*c as u64)) } } @else { td { "—" } td { "—" } } }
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
    feuille("depots", "fond-brume", "Dépôts", "04", html! { (pluriel(x.liste.len() as u64, "dépôt", "dépôts")) }, "Tes projets publics, du plus étoilé au plus discret.", html! {
        div.deux.quatre {
            (mise_en_avant("Le plus étoilé", &x.plus_etoile, &|d| pluriel(d.etoiles, "étoile", "étoiles")))
            (mise_en_avant("Le plus forké", &x.plus_forke, &|d| pluriel(d.forks, "fork", "forks")))
            (mise_en_avant("Le plus de commits", &x.plus_contribue, &|d| pluriel(d.commits_total, "commit", "commits")))
            (mise_en_avant("Le premier", &x.premier, &|d| format!("créé en {}", d.cree_le.year())))
        }
        div.chiffres {
            @if let Some((n, c)) = &x.plus_actif { (chiffre(n.split('/').nth(1).unwrap_or(n).to_string(), "Le plus actif sur la période", Some(pluriel(*c, "commit", "commits")))) }
            (chiffre(x.crees.to_string(), "Créés sur la période", None))
            (chiffre(x.archives.to_string(), "Archivés", None))
            (chiffre(x.forks_possedes.to_string(), "Forks", None))
        }
        @if !x.par_langage.is_empty() {
            h3 { "Par langage" }
            (horizontales(&x.par_langage.iter().take(10).map(|(n, c)| (n.clone(), *c as f64, c.to_string())).collect::<Vec<_>>()))
        }
        h3 #liste { "Tous tes dépôts" }
        form.filtres hidden {
            label { "Langage " select name="langage" { option value="" { "Tous" } @for l in &langages { option value=(l) { (l) } } } }
            label { "Type " select name="type" { option value="" { "Tous" } option value="source" { "Sources" } option value="fork" { "Forks" } option value="archive" { "Archivés" } } }
            output name="compte" {}
        }
        div.liste #liste-depots { @for d in &x.liste { (ligne_depot(d)) } }
    })
}

fn collaborations(t: &Tableau, p: &Profil) -> Markup {
    feuille("collaborations", "fond-jaune", "Collaborations", "05", html! { "En équipe" }, "Les projets que tu partages avec d'autres.", html! {
        @match &t.collab {
            None => {
                @if en_cours(&p.etat) { p.lire { "Calcul en cours : DevStats parcourt les contributeurs de tes dépôts…" } }
                @else { p.lire { "Pas encore disponible : lance une mise à jour." } }
            }
            Some(c) => {
                div.chiffres {
                    (chiffre(format!("≈ {}", milliers(c.nb as u64)), "Collaborateurs", Some("contributeurs des dépôts où tu as commité".into())))
                    (chiffre(milliers(c.prs_externes as u64), "PR fusionnées ailleurs", Some("dans les dépôts d'autres développeurs".into())))
                    (chiffre(milliers(c.projets_externes.len() as u64), "Projets externes", None))
                }
                div.deux {
                    @if let Some(f) = &c.frequent {
                        div.gros {
                            span.kicker { "Collaborateur le plus fréquent" }
                            span.place { a href={ "https://github.com/" (f.login) } target="_blank" rel="noopener" { "@" (f.login) } }
                            span { (pluriel(f.depots, "dépôt", "dépôts")) " en commun" }
                        }
                    }
                    @if !c.projets_externes.is_empty() || !c.depots_prs_externes.is_empty() {
                        div {
                            h3 { "Dans les dépôts des autres" }
                            ul.top-liste {
                                @for n in c.projets_externes.iter().chain(c.depots_prs_externes.iter().filter(|x| !c.projets_externes.contains(x))).take(15) { li { (lien_depot(n)) } }
                            }
                        }
                    }
                }
                p.source { "Le nombre de collaborateurs est une estimation (dépôts les plus actifs seulement, bots exclus)." }
            }
        }
    })
}

fn records(t: &Tableau) -> Markup {
    let g = &t.generales;
    let h = &t.habitudes;
    feuille("records", "fond-papier", "Records personnels", "06", html! { "Tes records" }, "Les chiffres dont tu peux être fier.", html! {
        div.chiffres {
            (chiffre(milliers(g.serie as u64), "Jours d'affilée", g.serie_bornes.map(|(a, b)| dates(a, b))))
            @if let Some((j, n)) = h.plus_grosse_journee { (chiffre(milliers(n as u64), "Contributions en une journée", Some(dates(j, j)))) }
            @if let Some((a, m, n)) = h.mois_record { (chiffre(milliers(n as u64), "Contributions en un mois", Some(format!("{} {a}", MOIS[(m - 1) as usize])))) }
            @if let Some((a, n)) = g.annee_record { (chiffre(milliers(n as u64), "Contributions en une année", Some(a.to_string()))) }
            @if let Some(d) = &t.depots.plus_etoile { (chiffre(milliers(d.etoiles as u64), "Étoiles sur un dépôt", Some(d.nom().to_string()))) }
            @if let Some((n, c)) = &t.depots.plus_actif { (chiffre(milliers(*c as u64), "Commits dans un seul dépôt", Some(n.split('/').nth(1).unwrap_or(n).to_string()))) }
        }
    })
}

fn progression(t: &Tableau, base: &str) -> Markup {
    let s = &t.progression.annees;
    let et: Vec<String> = s.iter().map(|x| x.annee.to_string()).collect();
    let entier = |v: f64| format!("{}", v.round() as i64);
    feuille("progression", "fond-papier", "Progression", "07", html! { "Année après année" }, "Ton évolution depuis ton arrivée sur GitHub.", html! {
        @if s.is_empty() { p.discret { "Pas encore d'année d'activité." } }
        @else {
            @if let Some((c, pr)) = t.progression.a_date {
                p.lire { "Cette année à date : " b { (pluriel(c, "contribution", "contributions")) } ", contre " (milliers(pr as u64)) " à la même date l'an dernier" @if pr > 0 { " (" (signe((c as f64 - pr as f64) / pr as f64 * 100.0)) ")" } "." }
            }
            div.deux {
                div { h3 { "Contributions par année" } (barres("Contributions par année", &et, &[("Contributions", s.iter().map(|x| x.contributions as f64).collect())], &entier)) }
                div { h3 { "Dépôts possédés (cumul)" } (barres("Dépôts possédés à la fin de chaque année", &et, &[("Dépôts", t.progression.depots_cumules.iter().map(|x| x.1 as f64).collect())], &entier)) }
            }
            h3 { "Comparaison des années" }
            div.tableau-defile {
                table.donnees {
                    thead { tr { th { "Année" } th { "Contributions" } th { "Évolution" } th { "Commits" } th { "PR" } th { "Jours actifs" } th { "Série" } th { "Langage" } } }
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
            @if s.len() > 1 { p { a.bouton.secondaire href={ (base) "/comparer" } { "Comparer deux années" } } }
        }
    })
}

/// +12 % / −8 %.
pub fn signe(x: f64) -> String {
    let r = x.round() as i64;
    if r > 0 { format!("+{r} %") } else if r < 0 { format!("−{} %", -r) } else { "=".into() }
}

pub fn page_comparer(p: &Profil, annees: &[i32], c: Option<&Comparaison>) -> String {
    let base = format!("/u/{}", p.login);
    let lignes = |c: &Comparaison| -> Vec<(&'static str, String, String, Option<f64>)> {
        let n = |x: u32| milliers(x as u64);
        let evo = |a: u32, b: u32| (a > 0).then(|| (b as f64 - a as f64) / a as f64 * 100.0);
        let (a, b) = (&c.a, &c.b);
        vec![
            ("Contributions", n(a.contributions), n(b.contributions), c.progression_contributions),
            ("Commits", n(a.commits), n(b.commits), evo(a.commits, b.commits)),
            ("Pull requests", n(a.prs), n(b.prs), evo(a.prs, b.prs)),
            ("Issues", n(a.issues), n(b.issues), evo(a.issues, b.issues)),
            ("Jours actifs", n(a.jours_actifs), n(b.jours_actifs), evo(a.jours_actifs, b.jours_actifs)),
            ("Plus longue série", n(a.serie), n(b.serie), evo(a.serie, b.serie)),
            ("Plus grosse journée", n(a.plus_grosse_journee), n(b.plus_grosse_journee), evo(a.plus_grosse_journee, b.plus_grosse_journee)),
            ("Dépôts créés", n(a.depots_crees), n(b.depots_crees), evo(a.depots_crees, b.depots_crees)),
            ("Langage principal", a.langage.clone().unwrap_or("—".into()), b.langage.clone().unwrap_or("—".into()), None),
        ]
    };
    page(
        Page { titre: &format!("{} — comparer deux années — DevStats", p.affiche()), description: "Comparaison de deux années d'activité GitHub.", chemin: &format!("{base}/comparer"), noindex: true, ..Default::default() },
        html! {
            section.sheet {
                div.section-top { span.kicker { "@" (p.login) } span.index-mark { "⇄" } }
                div.title-row { h2.heading { "Comparer" span.point { "." } } p { "Deux années côte à côte. " a href=(base) { "Retour au profil" } } }
                @if annees.len() < 2 {
                    p.lire { "Il faut au moins deux années d'activité pour comparer." }
                } @else if let Some(c) = c {
                    form.filtres method="get" {
                        label { "Année " select name="a" { @for x in annees { option value=(x) selected[*x == c.a.annee] { (x) } } } }
                        label { "contre " select name="b" { @for x in annees { option value=(x) selected[*x == c.b.annee] { (x) } } } }
                        button.bouton type="submit" { "Comparer" }
                    }
                    div.tableau-defile {
                        table.donnees {
                            thead { tr { th {} th { (c.a.annee) } th { (c.b.annee) } th { "Évolution" } } }
                            tbody { @for (l, a, b, e) in lignes(c) { tr { th { (l) } td { (a) } td { (b) } td { (e.map(signe).unwrap_or("—".into())) } } } }
                        }
                    }
                }
            }
        },
    )
}
