//! Images à partager : story 1080×1920 et cartes 1080×1080, gabarits SVG remplis côté serveur, rendus en PNG par resvg.

use crate::model::{Annee, Profil};
use crate::stats::calendrier::{nom_jour, nom_mois};
use crate::stats::{Periode, Tableau};
use crate::web::composants::{dates, milliers};
use anyhow::{Context, Result};
use chrono::{Datelike, NaiveDate};
use resvg::{tiny_skia, usvg};
use std::fmt::Write;
use std::sync::{Arc, OnceLock};

const POLICES: [&[u8]; 4] = [
    include_bytes!("../fonts-ttf/dm-sans.ttf"),
    include_bytes!("../fonts-ttf/dm-mono-400.ttf"),
    include_bytes!("../fonts-ttf/dm-mono-500.ttf"),
    include_bytes!("../fonts-ttf/space-grotesk.ttf"),
];

const W: f64 = 1080.0;
const M: f64 = 60.0;
const BLEU: &str = "#2447d6";
const CORAIL: &str = "#f08a6c";
const JAUNE: &str = "#e7ec7b";
const ENCRE: &str = "#1e2329";
const PAPIER: &str = "#f7f4ec";
const GRIS: &str = "#5b646c";
const NIVEAUX: [&str; 5] = ["#e9e6dc", "#c4cdf3", "#8a9ce9", "#5068df", "#2447d6"];
const NIVEAUX_SOMBRE: [&str; 5] = ["#2c343b", "#3b4a8f", "#4b63c9", "#6f86ef", "#b9c6ff"];
/// Noms tels qu'enregistrés dans les fichiers de police (variables : la graisse passe par l'axe wght).
const DISPLAY: &str = "Space Grotesk Light";
const MONO: &str = "DM Mono";
const SANS: &str = "DM Sans 9pt";

/// Cartes individuelles disponibles.
pub const CARTES: [&str; 8] = ["contributions", "langage", "serie", "journee", "etoiles", "habitudes", "annee", "chaleur"];

/// Coupe au caractère (jamais au milieu d'un caractère) et termine par « … ».
pub fn tronquer(s: &str, max: usize) -> String {
    let s = s.trim();
    if s.chars().count() <= max {
        return s.to_string();
    }
    let mut t: String = s.chars().take(max.saturating_sub(1)).collect();
    t = t.trim_end().to_string();
    t.push('…');
    t
}

fn xml(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

#[allow(clippy::too_many_arguments)]
fn texte(svg: &mut String, x: f64, y: f64, famille: &str, taille: f64, graisse: u32, couleur: &str, extra: &str, contenu: &str) {
    let _ = write!(svg, r#"<text x="{x:.0}" y="{y:.0}" font-family="{famille}" font-size="{taille:.0}" font-weight="{graisse}" fill="{couleur}" {extra}>{}</text>"#, xml(contenu));
}

fn base64(o: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(o.len().div_ceil(3) * 4);
    for c in o.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            if i <= c.len() {
                s.push(T[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                s.push('=');
            }
        }
    }
    s
}

/// Type d'image reconnu à ses premiers octets (PNG, JPEG, GIF seulement).
fn type_image(o: &[u8]) -> Option<&'static str> {
    if o.starts_with(b"\x89PNG") {
        Some("image/png")
    } else if o.starts_with(&[0xFF, 0xD8]) {
        Some("image/jpeg")
    } else if o.starts_with(b"GIF8") {
        Some("image/gif")
    } else {
        None
    }
}

fn initiales(p: &Profil) -> String {
    p.affiche().chars().filter(|c| c.is_alphanumeric()).take(2).collect::<String>().to_uppercase()
}

/// Carte de chaleur d'une année à la position donnée ; renvoie sa hauteur.
fn chaleur(s: &mut String, jours: &[(NaiveDate, u32)], annee: i32, x0: f64, y0: f64, case: f64, sombre: bool) -> f64 {
    let Some(debut) = NaiveDate::from_ymd_opt(annee, 1, 1) else { return 0.0 };
    let origine = debut - chrono::Duration::days(debut.weekday().num_days_from_monday() as i64);
    let max = jours.iter().filter(|(d, _)| d.year() == annee).map(|j| j.1).max().unwrap_or(0);
    let pas = case * 1.18;
    let couleurs = if sombre { NIVEAUX_SOMBRE } else { NIVEAUX };
    let mut d = debut;
    while d.year() == annee {
        let n = jours.iter().find(|(x, _)| *x == d).map(|j| j.1).unwrap_or(0);
        let niv = if n == 0 || max == 0 { 0 } else { (((n as f64 / max as f64) * 4.0).ceil() as usize).clamp(1, 4) };
        let x = x0 + ((d - origine).num_days() / 7) as f64 * pas;
        let y = y0 + d.weekday().num_days_from_monday() as f64 * pas;
        let _ = write!(s, r#"<rect x="{x:.1}" y="{y:.1}" width="{case:.1}" height="{case:.1}" rx="2" fill="{}"/>"#, couleurs[niv]);
        match d.succ_opt() {
            Some(n) => d = n,
            None => break,
        }
    }
    7.0 * pas
}

/// Année affichée par défaut quand la période est « depuis le début ».
fn annee_de(periode: Periode, annees: &[Annee]) -> Option<i32> {
    match periode {
        Periode::Annee(a) => annees.iter().any(|x| x.annee == a).then_some(a),
        Periode::Total => annees.iter().rev().find(|a| a.contributions() > 0).map(|a| a.annee),
    }
}

fn kicker(periode: Periode) -> String {
    match periode {
        Periode::Annee(a) => format!("DEVSTATS · WRAPPED {a}"),
        Periode::Total => "DEVSTATS · WRAPPED".into(),
    }
}

fn pied(s: &mut String, h: f64, p: &Profil) {
    let _ = write!(s, r#"<rect x="{M}" y="{}" width="{}" height="2" fill="{ENCRE}"/>"#, h - 120.0, W - 2.0 * M);
    let _ = write!(s, r#"<text x="{M}" y="{:.0}" font-family="{DISPLAY}" font-size="40" font-weight="700" fill="{ENCRE}" letter-spacing="-1">DEV<tspan fill="{BLEU}">STATS.</tspan></text>"#, h - 62.0);
    texte(s, W - M, h - 66.0, MONO, 26.0, 500, BLEU, r#"text-anchor="end""#, &format!("@{} · devstats.arthurp.fr", tronquer(&p.login, 20)));
}

/// Valeur en très gros : taille adaptée à sa longueur.
fn taille_valeur(v: &str, grande: f64) -> (f64, usize) {
    match v.chars().count() {
        0..=4 => (grande, 4),
        5..=6 => (grande * 0.75, 6),
        7..=9 => (grande * 0.55, 9),
        _ => (grande * 0.42, 13),
    }
}

/// Chiffres de la story : (valeur, libellé), sans zéro sauf les contributions.
fn tuiles(t: &Tableau) -> Vec<(String, String)> {
    let g = &t.generales;
    let mut v = vec![(milliers(g.contributions as u64), if g.contributions > 1 { "Contributions".into() } else { (crate::langue::t("Contribution", "Contribution")).into() })];
    if let Some(l) = &t.langages.favori {
        v.push((l.clone(), (crate::langue::t("Langage favori", "Favourite language")).into()));
    }
    let n = t.depots.liste.len() as u64;
    if n > 0 {
        v.push((milliers(n), if n > 1 { (crate::langue::t("Dépôts", "Repositories")).into() } else { (crate::langue::t("Dépôt", "Repository")).into() }));
    }
    if g.etoiles > 0 {
        v.push((milliers(g.etoiles as u64), if g.etoiles > 1 { (crate::langue::t("Étoiles", "Stars")).into() } else { (crate::langue::t("Étoile", "Star")).into() }));
    }
    if let Some((_, n)) = t.habitudes.plus_grosse_journee {
        v.push((milliers(n as u64), (crate::langue::t("Record en un jour", "Best day")).into()));
    }
    if g.serie > 0 {
        v.push((milliers(g.serie as u64), (crate::langue::t("Jours de série", "Day streak")).into()));
    }
    v
}

pub fn story_svg(p: &Profil, t: &Tableau, periode: Periode, annees: &[Annee], avatar: Option<&[u8]>) -> String {
    let h = 1920.0;
    let mut s = format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{h}" viewBox="0 0 {W} {h}">"#);
    let _ = write!(s, r#"<rect width="{W}" height="{h}" fill="{PAPIER}"/><rect x="{}" y="0" width="{}" height="16" fill="{BLEU}"/>"#, W * 0.7, W * 0.3);
    texte(&mut s, M, 130.0, MONO, 30.0, 500, ENCRE, r#"letter-spacing="5""#, &kicker(periode));
    let _ = write!(s, r#"<rect x="{M}" y="160" width="{}" height="2" fill="{ENCRE}"/>"#, W - 2.0 * M);

    // Portrait rond (avatar ou initiales), nom et pseudo.
    let (cx, cy, r) = (M + 110.0, 320.0, 110.0);
    match avatar.and_then(|o| Some((type_image(o)?, o))) {
        Some((mime, o)) => {
            let _ = write!(s, r#"<defs><clipPath id="rond"><circle cx="{cx}" cy="{cy}" r="{r}"/></clipPath></defs><image x="{}" y="{}" width="{}" height="{}" preserveAspectRatio="xMidYMid slice" clip-path="url(#rond)" href="data:{mime};base64,{}"/>"#, cx - r, cy - r, 2.0 * r, 2.0 * r, base64(o));
        }
        None => {
            let _ = write!(s, r##"<circle cx="{cx}" cy="{cy}" r="{r}" fill="#dfe6f8"/>"##);
            texte(&mut s, cx, cy + 32.0, DISPLAY, 92.0, 700, BLEU, r#"text-anchor="middle""#, &initiales(p));
        }
    }
    let _ = write!(s, r#"<circle cx="{cx}" cy="{cy}" r="{r}" fill="none" stroke="{ENCRE}" stroke-width="4"/>"#);
    let xn = cx + r + 40.0;
    let nom = p.affiche().to_uppercase();
    let (tn, max) = match nom.chars().count() {
        0..=10 => (96.0, 10),
        11..=14 => (72.0, 14),
        _ => (58.0, 18),
    };
    texte(&mut s, xn, cy + 10.0, DISPLAY, tn, 700, ENCRE, r#"letter-spacing="-3""#, &tronquer(&nom, max));
    texte(&mut s, xn, cy + 70.0, MONO, 34.0, 500, BLEU, "", &format!("@{}", tronquer(&p.login, 24)));

    let mut y = 520.0;
    let _ = write!(s, r#"<g transform="rotate(-3 {M} {y})">"#);
    texte(&mut s, M, y, DISPLAY, 58.0, 500, CORAIL, "", &tronquer(&t.archetype.titre().to_lowercase(), 26));
    s.push_str("</g>");
    y += 50.0;

    // Tuiles de chiffres, deux colonnes.
    let cs = tuiles(t);
    let (tw, th, gap) = ((W - 2.0 * M - 30.0) / 2.0, 220.0, 26.0);
    let couleurs = [BLEU, CORAIL, JAUNE];
    for (i, (v, l)) in cs.iter().enumerate() {
        let x = M + (i % 2) as f64 * (tw + gap);
        let yt = y + (i / 2) as f64 * (th + gap);
        let _ = write!(s, r##"<rect x="{x:.0}" y="{yt:.0}" width="{tw:.0}" height="{th:.0}" fill="#fff" stroke="{ENCRE}" stroke-width="2"/><rect x="{x:.0}" y="{yt:.0}" width="{tw:.0}" height="12" fill="{}"/>"##, couleurs[i % 3]);
        let (taille, max) = taille_valeur(v, 124.0);
        texte(&mut s, x + 30.0, yt + 40.0 + taille * 0.8, DISPLAY, taille, 700, ENCRE, r#"letter-spacing="-3""#, &tronquer(v, max));
        texte(&mut s, x + 32.0, yt + th - 28.0, MONO, 26.0, 500, GRIS, r#"letter-spacing="3""#, &l.to_uppercase());
    }
    y += cs.len().div_ceil(2) as f64 * (th + gap) + 10.0;

    // Bandeau sombre : la carte de chaleur de l'année, ou la meilleure année.
    let bande = 250.0;
    if y + bande < h - 140.0 {
        match (periode, annee_de(periode, annees)) {
            (Periode::Annee(a), Some(_)) => {
                let _ = write!(s, r#"<rect x="{M}" y="{y:.0}" width="{}" height="{bande}" fill="{ENCRE}"/>"#, W - 2.0 * M);
                texte(&mut s, M + 40.0, y + 55.0, MONO, 24.0, 500, JAUNE, r#"letter-spacing="4""#, &if crate::langue::en() { format!("EVERY DAY OF {a}") } else { format!("CHAQUE JOUR DE {a}") });
                let jours = annees.iter().find(|x| x.annee == a).map(|x| x.jours.as_slice()).unwrap_or(&[]);
                chaleur(&mut s, jours, a, M + 36.0, y + 90.0, 14.0, true);
            }
            _ => {
                if let Some((a, n)) = t.generales.annee_record {
                    let _ = write!(s, r#"<rect x="{M}" y="{y:.0}" width="{}" height="{bande}" fill="{ENCRE}"/><rect x="{M}" y="{y:.0}" width="16" height="{bande}" fill="{JAUNE}"/>"#, W - 2.0 * M);
                    texte(&mut s, M + 50.0, y + 60.0, MONO, 24.0, 500, JAUNE, r#"letter-spacing="4""#, crate::langue::t("MEILLEURE ANNÉE", "BEST YEAR"));
                    texte(&mut s, M + 48.0, y + 170.0, DISPLAY, 120.0, 700, PAPIER, r#"letter-spacing="-4""#, &a.to_string());
                    texte(&mut s, M + 400.0, y + 165.0, SANS, 40.0, 400, PAPIER, "", &format!("{} contributions", milliers(n as u64)));
                }
            }
        }
    }
    pied(&mut s, h, p);
    s.push_str("</svg>");
    s
}

/// Une carte carrée : grande valeur, libellé, détail, et éventuellement un graphique.
pub fn carte_svg(cle: &str, p: &Profil, t: &Tableau, periode: Periode, annees: &[Annee]) -> Option<String> {
    let g = &t.generales;
    let hb = &t.habitudes;
    let (titre, valeur, libelle, detail): (&str, String, String, Option<String>) = match cle {
        "contributions" if g.contributions > 0 => ((crate::langue::t("Ton activité", "Your activity")), milliers(g.contributions as u64), "contributions".into(), Some(format!("{} commits · {} pull requests · {} issues", milliers(g.commits as u64), g.prs, g.issues))),
        "langage" => ((crate::langue::t("Ton langage", "Your language")), t.langages.favori.clone()?, (if crate::langue::en() { format!("{} languages in total", t.langages.nb) } else { format!("{} langages au total", t.langages.nb) }), None),
        "serie" if g.serie > 0 => ((crate::langue::t("Ta plus longue série", "Your longest streak")), milliers(g.serie as u64), if g.serie > 1 { (crate::langue::t("jours d'affilée", "days in a row")).into() } else { (crate::langue::t("jour", "day")).into() }, g.serie_bornes.map(|(a, b)| dates(a, b))),
        "journee" => {
            let (j, n) = hb.plus_grosse_journee?;
            ((crate::langue::t("Ton record", "Your record")), milliers(n as u64), (crate::langue::t("contributions en une journée", "contributions in one day")).into(), Some(dates(j, j)))
        }
        "etoiles" if g.etoiles > 0 => ((crate::langue::t("Tes étoiles", "Your stars")), milliers(g.etoiles as u64), (crate::langue::t("étoiles reçues", "stars received")).into(), t.depots.plus_etoile.as_ref().map(|d| if crate::langue::en() { format!("{} of them on {}", d.etoiles, tronquer(d.nom(), 26)) } else { format!("dont {} sur {}", d.etoiles, tronquer(d.nom(), 26)) })),
        "habitudes" => ((crate::langue::t("Ton jour de code", "Your coding day")), nom_jour(hb.jour_favori?).to_string(), (crate::langue::t("ton jour favori", "your favourite day")).into(), Some(match hb.heure_favorite { Some(h) => if crate::langue::en() { format!("around {h}:00 (Paris time) · {}% at weekends", hb.weekend.1.round()) } else { format!("vers {h} h (heure de Paris) · {} % le week-end", hb.weekend.1.round()) }, None => if crate::langue::en() { format!("{}% at weekends", hb.weekend.1.round()) } else { format!("{} % le week-end", hb.weekend.1.round()) } })),
        "annee" => match periode {
            Periode::Total => {
                let (a, n) = g.annee_record?;
                ((crate::langue::t("Ta meilleure année", "Your best year")), a.to_string(), format!("{} contributions", milliers(n as u64)), None)
            }
            Periode::Annee(a) if g.contributions > 0 => ((crate::langue::t("Ton année", "Your year")), a.to_string(), format!("{} contributions", milliers(g.contributions as u64)), Some(if crate::langue::en() { format!("{} active days{}", g.jours_actifs, hb.mois_record.map(|(_, m, _)| if crate::langue::en() { format!(" · best month {}", nom_mois(m)) } else { format!(" · record en {}", nom_mois(m)) }).unwrap_or_default()) } else { format!("{} jours actifs{}", g.jours_actifs, hb.mois_record.map(|(_, m, _)| if crate::langue::en() { format!(" · best month {}", nom_mois(m)) } else { format!(" · record en {}", nom_mois(m)) }).unwrap_or_default()) })),
            _ => return None,
        },
        "chaleur" => {
            let a = annee_de(periode, annees)?;
            let x = annees.iter().find(|x| x.annee == a)?;
            if x.contributions() == 0 {
                return None;
            }
            ((crate::langue::t("Chaque jour", "Every day")), a.to_string(), format!("{} contributions", milliers(x.contributions() as u64)), None)
        }
        _ => return None,
    };
    let h = 1080.0;
    let mut s = format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{h}" viewBox="0 0 {W} {h}">"#);
    let _ = write!(s, r#"<rect width="{W}" height="{h}" fill="{PAPIER}"/><rect x="{}" y="0" width="{}" height="16" fill="{BLEU}"/>"#, W * 0.7, W * 0.3);
    texte(&mut s, M, 120.0, MONO, 28.0, 500, ENCRE, r#"letter-spacing="5""#, &kicker(periode));
    let _ = write!(s, r#"<rect x="{M}" y="150" width="{}" height="2" fill="{ENCRE}"/>"#, W - 2.0 * M);
    texte(&mut s, M, 250.0, DISPLAY, 56.0, 500, CORAIL, "", titre);
    let (taille, max) = taille_valeur(&valeur, 280.0);
    let yv = 290.0 + taille * 0.82;
    texte(&mut s, M - 8.0, yv, DISPLAY, taille, 700, ENCRE, r#"letter-spacing="-8""#, &tronquer(&valeur, max));
    texte(&mut s, M, yv + 70.0, MONO, 34.0, 500, BLEU, r#"letter-spacing="3""#, &tronquer(&libelle.to_uppercase(), 40));
    let mut y = yv + 140.0;
    if let Some(d) = &detail {
        texte(&mut s, M, y, SANS, 38.0, 400, GRIS, "", &tronquer(d, 46));
        y += 60.0;
    }
    match cle {
        "langage" => {
            let barres: Vec<(String, f64)> = match periode {
                Periode::Total => t.langages.repartition.iter().take(4).cloned().collect(),
                Periode::Annee(a) => {
                    let l = t.langages.par_annee.iter().find(|x| x.0 == a).map(|x| x.1.clone()).unwrap_or_default();
                    let somme: u32 = l.iter().map(|x| x.1).sum::<u32>().max(1);
                    l.into_iter().take(4).map(|(n, c)| (n, c as f64 / somme as f64 * 100.0)).collect()
                }
            };
            for (i, (n, v)) in barres.iter().enumerate() {
                let yb = y + i as f64 * 52.0;
                if yb > h - 170.0 {
                    break;
                }
                texte(&mut s, M, yb + 28.0, MONO, 26.0, 500, ENCRE, "", &tronquer(n, 14));
                let larg = (W - 2.0 * M - 400.0) * v / 100.0;
                let _ = write!(s, r#"<rect x="{}" y="{:.0}" width="{:.0}" height="30" fill="{}"/>"#, M + 280.0, yb + 4.0, larg.max(4.0), [BLEU, CORAIL, JAUNE, GRIS][i % 4]);
                texte(&mut s, W - M, yb + 28.0, MONO, 26.0, 500, GRIS, r#"text-anchor="end""#, &format!("{} %", v.round()));
            }
        }
        "chaleur" => {
            if let Some(a) = annee_de(periode, annees) {
                let jours = annees.iter().find(|x| x.annee == a).map(|x| x.jours.as_slice()).unwrap_or(&[]);
                chaleur(&mut s, jours, a, M, y.min(h - 330.0), 15.3, false);
            }
        }
        _ => {}
    }
    pied(&mut s, h, p);
    s.push_str("</svg>");
    Some(s)
}

fn resolveur() -> &'static usvg::FontdbResolver {
    static R: OnceLock<usvg::FontdbResolver> = OnceLock::new();
    R.get_or_init(|| {
        usvg::FontdbResolver::new(|| {
            let mut db = usvg::fontdb::Database::new();
            for p in POLICES {
                db.load_font_data(p.to_vec());
            }
            Arc::new(db)
        })
    })
}

/// Rendu PNG à la taille déclarée par le SVG.
pub fn png(svg: &str) -> Result<Vec<u8>> {
    let opt = usvg::Options { font_family: SANS.into(), ..Default::default() };
    let res = usvg::Resolvers { font: resolveur(), ..Default::default() };
    let arbre = usvg::Tree::from_str(svg, &opt, &res).context("SVG de l'image")?;
    let taille = arbre.size().to_int_size();
    let mut pix = tiny_skia::Pixmap::new(taille.width(), taille.height()).context("image")?;
    resvg::render(&arbre, tiny_skia::Transform::default(), &mut pix.as_mut());
    pix.encode_png().context("encodage PNG")
}
