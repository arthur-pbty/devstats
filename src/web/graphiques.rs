//! Graphiques SVG générés côté serveur (aucune bibliothèque JS, aucun style en ligne).

use maud::{html, Markup, PreEscaped};

fn echapper(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// Barres verticales : une par étiquette. `series` = plusieurs valeurs par étiquette (barres groupées).
pub fn barres(titre: &str, etiquettes: &[String], series: &[(&str, Vec<f64>)], format: &dyn Fn(f64) -> String) -> Markup {
    let n = etiquettes.len().max(1);
    let (w, h, mx, mb, mt) = (720.0_f64, 250.0_f64, 16.0_f64, 30.0_f64, 26.0_f64);
    let max = series.iter().flat_map(|(_, v)| v.iter().copied()).fold(0.0_f64, f64::max).max(1.0);
    let bande = (w - 2.0 * mx) / n as f64;
    let k = series.len().max(1) as f64;
    let larg = (bande * 0.7 / k).min(46.0);
    let mut svg = format!(r#"<svg class="graphe" viewBox="0 0 {w} {h}" role="img" aria-label="{}">"#, echapper(titre));
    svg += &format!(r#"<line class="base" x1="{mx}" x2="{}" y1="{}" y2="{}"/>"#, w - mx, h - mb, h - mb);
    for (i, et) in etiquettes.iter().enumerate() {
        let cx = mx + bande * (i as f64 + 0.5);
        for (s, (nom, v)) in series.iter().enumerate() {
            let val = v.get(i).copied().unwrap_or(0.0);
            let hh = (h - mb - mt) * val / max;
            let x = cx - larg * k / 2.0 + larg * s as f64;
            let y = h - mb - hh;
            svg += &format!(r#"<rect class="serie{s}" x="{x:.1}" y="{y:.1}" width="{:.1}" height="{hh:.1}"><title>{} — {} : {}</title></rect>"#, larg - 2.0, echapper(et), echapper(nom), format(val));
            if val > 0.0 {
                svg += &format!(r#"<text class="valeur" x="{:.1}" y="{:.1}">{}</text>"#, x + (larg - 2.0) / 2.0, y - 5.0, format(val));
            }
        }
        svg += &format!(r#"<text class="etiquette" x="{cx:.1}" y="{:.1}">{}</text>"#, h - 10.0, echapper(et));
    }
    svg += "</svg>";
    html! {
        figure.figure {
            (PreEscaped(svg))
            @if series.len() > 1 {
                figcaption.legende { @for (s, (nom, _)) in series.iter().enumerate() { span { i class={"pastille-serie serie" (s)} {} (nom) } } }
            }
        }
    }
}

/// Courbe de la place relative par année (haut = premier).
pub fn courbe_relative(titre: &str, points: &[(String, Option<f64>)]) -> Option<Markup> {
    let pts: Vec<(usize, &String, f64)> = points.iter().enumerate().filter_map(|(i, (e, v))| Some((i, e, (*v)?))).collect();
    if pts.len() < 2 {
        return None;
    }
    let (w, h, mx, my) = (720.0_f64, 250.0_f64, 60.0_f64, 30.0_f64);
    let n = points.len().max(2);
    let x = |i: usize| mx + i as f64 * (w - 2.0 * mx) / (n - 1) as f64;
    let y = |r: f64| my + r.clamp(0.0, 1.0) * (h - 2.0 * my);
    let mut svg = format!(r#"<svg class="graphe" viewBox="0 0 {w} {h}" role="img" aria-label="{}">"#, echapper(titre));
    for (r, t) in [(0.0, "1er"), (0.5, "milieu"), (1.0, "dernier")] {
        svg += &format!(r#"<line class="grille" x1="{mx}" x2="{}" y1="{y:.1}" y2="{y:.1}"/><text class="axe" x="{}" y="{:.1}">{t}</text>"#, w - mx, mx - 8.0, y(r) + 4.0, y = y(r));
    }
    let ligne: Vec<String> = pts.iter().map(|(i, _, r)| format!("{:.1},{:.1}", x(*i), y(*r))).collect();
    svg += &format!(r#"<polyline class="courbe" points="{}"/>"#, ligne.join(" "));
    for (i, e, r) in &pts {
        let t = if crate::langue::en() { format!("top {}%", ((r * 100.0).round() as i64).max(1)) } else { format!("top {} %", ((r * 100.0).round() as i64).max(1)) };
        svg += &format!(r#"<circle class="point" cx="{:.1}" cy="{:.1}" r="5"><title>{} : {t}</title></circle><text class="etiquette-point" x="{:.1}" y="{:.1}">{t}</text>"#, x(*i), y(*r), echapper(e), x(*i), y(*r) - 11.0);
    }
    for (i, (e, _)) in points.iter().enumerate() {
        svg += &format!(r#"<text class="etiquette" x="{:.1}" y="{:.1}">{}</text>"#, x(i), h - 6.0, echapper(e));
    }
    svg += "</svg>";
    Some(html! { figure.figure { (PreEscaped(svg)) } })
}

/// Barres horizontales (comparaison entre classes).
pub fn horizontales(lignes: &[(String, f64, String)]) -> Markup {
    let max = lignes.iter().map(|l| l.1).fold(0.0_f64, f64::max).max(0.0001);
    html! {
        ul.horizontales {
            @for (nom, v, texte) in lignes {
                li {
                    span.h-nom { (nom) }
                    span.h-barre { (PreEscaped(format!(r#"<svg viewBox="0 0 100 10" preserveAspectRatio="none" aria-hidden="true"><rect width="{:.1}" height="10"/></svg>"#, (100.0 * v / max).max(1.0)))) }
                    span.h-val { (texte) }
                }
            }
        }
    }
}

/// Carte de chaleur d'une année : une colonne par semaine (lundi en haut), 5 niveaux d'intensité.
pub fn chaleur(jours: &[(chrono::NaiveDate, u32)], annee: i32) -> Markup {
    use chrono::{Datelike, NaiveDate};
    let Some(debut) = NaiveDate::from_ymd_opt(annee, 1, 1) else { return html! {} };
    let origine = debut - chrono::Duration::days(debut.weekday().num_days_from_monday() as i64);
    let max = jours.iter().filter(|(d, _)| d.year() == annee).map(|j| j.1).max().unwrap_or(0);
    let niveau = |n: u32| if n == 0 || max == 0 { 0 } else { (((n as f64 / max as f64) * 4.0).ceil() as u32).clamp(1, 4) };
    let (c, g, mx, my) = (12.0_f64, 3.0_f64, 30.0_f64, 20.0_f64);
    let semaines = ((NaiveDate::from_ymd_opt(annee, 12, 31).unwrap_or(debut) - origine).num_days() / 7 + 1) as f64;
    let w = mx + semaines * (c + g);
    let h = my + 7.0 * (c + g);
    let mut svg = format!(r#"<svg class="chaleur" viewBox="0 0 {w:.0} {h:.0}" role="img" aria-label="Contributions {annee}, jour par jour">"#);
    for (i, j) in ["lun.", "mer.", "ven."].iter().enumerate() {
        svg += &format!(r#"<text class="axe" x="{:.0}" y="{:.1}">{j}</text>"#, mx - 6.0, my + (2 * i) as f64 * (c + g) + c - 2.0);
    }
    for m in 1..=12u32 {
        if let Some(d) = NaiveDate::from_ymd_opt(annee, m, 1) {
            let x = mx + ((d - origine).num_days() / 7) as f64 * (c + g);
            svg += &format!(r#"<text class="mois" x="{x:.0}" y="{:.0}">{}</text>"#, my - 7.0, super::composants::mois(m));
        }
    }
    let mut d = debut;
    while d.year() == annee {
        let n = jours.iter().find(|(x, _)| *x == d).map(|j| j.1).unwrap_or(0);
        let x = mx + ((d - origine).num_days() / 7) as f64 * (c + g);
        let y = my + d.weekday().num_days_from_monday() as f64 * (c + g);
        svg += &format!(r#"<rect class="niv{}" x="{x:.0}" y="{y:.0}" width="{c}" height="{c}" rx="2"><title>{} : {}</title></rect>"#, niveau(n), d.format("%d/%m/%Y"), super::composants::pluriel(n, "contribution", "contributions"));
        d = d.succ_opt().unwrap_or(d);
        if d.ordinal() == 1 { break; }
    }
    svg += "</svg>";
    html! {
        figure.figure.figure-chaleur {
            div.defile-h { (PreEscaped(svg)) }
            figcaption.legende-chaleur { (crate::langue::t("Moins ", "Less ")) @for k in 0..5 { i class={"case niv" (k)} {} } (crate::langue::t(" Plus", " More")) }
        }
    }
}
