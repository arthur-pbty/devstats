//! Graphiques SVG générés côté serveur (aucune bibliothèque JS, aucun style en ligne).
//!
//! Les places sont en pourcentage de la largeur et de la hauteur : le dessin s'étire avec l'écran, le texte garde sa taille.
//! Chaque texte porte la largeur de graphique à partir de laquelle il tient sans en toucher un autre (classes `d d…`, voir `.graphe .d`).

use maud::{html, Markup, PreEscaped};

fn echapper(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// Hauteur utile du graphique le plus bas et du plus haut (px), voir `.graphe` : 180 et 340 px moins les marges du haut et du bas.
const HAUTEURS: [f64; 2] = [122.0, 282.0];
/// Largeur d'un caractère de 12 px (px), chiffres et police à chasse fixe.
const CARACTERE: f64 = 7.2;
/// Largeurs de graphique où des textes apparaissent (px) : les mêmes que dans la feuille de styles.
const PALIERS: [u32; 15] = [290, 310, 325, 340, 360, 400, 440, 500, 540, 590, 680, 740, 860, 1000, 1200];
/// Le graphique le plus étroit (téléphone de 320 px).
const ETROIT: f64 = 256.0;

/// Texte d'un graphique : son point d'attache (parts de la largeur et de la hauteur), son décalage vers le bas et la place qu'il prend à gauche et à droite (px).
#[derive(Clone, Copy)]
struct Texte {
    x: f64,
    y: f64,
    dy: f64,
    gauche: f64,
    droite: f64,
}

impl Texte {
    fn centre(x: f64, y: f64, texte: &str) -> Self {
        let demi = texte.chars().count() as f64 * CARACTERE / 2.0;
        Texte { x, y, dy: 0.0, gauche: demi, droite: demi }
    }

    /// Deux textes sont-ils sur la même ligne, quelle que soit la hauteur du graphique ?
    fn meme_ligne(&self, autre: &Texte) -> bool {
        let [a, b] = HAUTEURS.map(|h| (self.y - autre.y) * h + self.dy - autre.dy);
        a.min(b) < 14.0 && a.max(b) > -14.0
    }
}

/// Barre : centre, demi-largeur et sommet, en parts.
#[derive(Clone, Copy)]
struct Barre {
    centre: f64,
    demi: f64,
    sommet: f64,
}

/// Largeur utile (px) à partir de laquelle chaque texte ne touche ni un texte plus important, ni une barre voisine plus haute, ni le cadre.
/// `textes` va du plus important au moins important ; `bord` : ce qu'un texte peut prendre dans la marge de gauche et dans celle de droite, `ecart` : l'espace entre deux textes (px).
fn largeurs(textes: &[Texte], barres: &[Barre], bord: (f64, f64), ecart: f64) -> Vec<f64> {
    let part = |px: f64, part: f64| if px <= 0.0 { 0.0 } else { px / part.max(1e-6) };
    textes
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let textes = textes[..i].iter().filter(|v| v.meme_ligne(t)).map(|v| {
                let (a, b) = if v.x < t.x { (v, t) } else { (t, v) };
                part(a.droite + b.gauche + ecart, b.x - a.x)
            });
            let barres = barres.iter().filter(|b| (b.centre - t.x).abs() > 1e-6 && t.y - b.sommet > 0.005).map(|b| part(t.droite.max(t.gauche) + 1.0, (b.centre - t.x).abs() - b.demi));
            let cadre = part(t.gauche - bord.0, t.x).max(part(t.droite - bord.1, 1.0 - t.x));
            textes.chain(barres).fold(cadre, f64::max)
        })
        .collect()
}

/// Classe qui n'affiche un texte qu'à partir de la largeur utile `l`, avec `marges` px autour. Rien s'il ne tient jamais.
fn palier(l: f64, marges: f64) -> Option<String> {
    let l = l + marges;
    if l <= ETROIT {
        return Some(String::new());
    }
    // au-delà de 860 px, le texte passe de 12 à 14 px
    let l = if l > 740.0 { l * 14.0 / 12.0 } else { l };
    PALIERS.iter().find(|p| l <= **p as f64).map(|p| format!(" d d{p}"))
}

/// Étiquettes sous le graphique ; `x` donne la place de chacune. Quand la place manque, il en reste une sur deux, puis sur quatre…
/// en partant de la dernière ; les heures vont par trois, puis par six, en partant de 0.
fn etiquettes(noms: &[String], x: &dyn Fn(usize) -> f64, marges: f64, bord: f64) -> String {
    let n = noms.len();
    let pas: &[usize] = if n == 24 { &[6, 3, 1] } else { &[8, 4, 2, 1] };
    let mut ordre: Vec<(usize, usize)> = Vec::with_capacity(n); // (rangée, étiquette)
    for (rangee, p) in pas.iter().enumerate() {
        for i in (0..n).step_by(*p).map(|i| if n == 24 { i } else { n - 1 - i }) {
            if !ordre.iter().any(|o| o.1 == i) {
                ordre.push((rangee, i));
            }
        }
    }
    let textes: Vec<Texte> = ordre.iter().map(|&(_, i)| Texte::centre(x(i), 1.0, &noms[i])).collect();
    let largeurs = largeurs(&textes, &[], (bord, bord), 3.0);
    let mut svg = String::new();
    for &(rangee, i) in &ordre {
        // une rangée s'affiche en entier ou pas du tout
        let l = ordre.iter().zip(&largeurs).filter(|(o, _)| o.0 <= rangee).map(|(_, l)| *l).fold(0.0, f64::max);
        if let Some(classe) = palier(l, marges) {
            svg += &format!(r#"<text class="etiquette{classe}" x="{:.2}%" y="100%" dy="20">{}</text>"#, x(i) * 100.0, echapper(&noms[i]));
        }
    }
    svg
}

/// Barres verticales : une par étiquette. `series` = plusieurs valeurs par étiquette (barres groupées).
pub fn barres(titre: &str, noms: &[String], series: &[(&str, Vec<f64>)], format: &dyn Fn(f64) -> String) -> Markup {
    const MARGES: f64 = 18.0;
    let n = noms.len().max(1) as f64;
    let max = series.iter().flat_map(|(_, v)| v.iter().copied()).fold(0.0_f64, f64::max).max(1.0);
    let k = series.len().max(1) as f64;
    let large = (0.7 / n / k).min(0.064);
    let centre = |i: usize| (i as f64 + 0.5) / n;
    let mut svg = format!(r#"<svg class="graphe" role="img" aria-label="{}"><line class="base" x1="0" x2="100%" y1="100%" y2="100%"/>"#, echapper(titre));
    let vide = series.iter().all(|(_, v)| v.iter().all(|x| *x <= 0.0));
    let mut boites = Vec::new();
    let mut valeurs = Vec::new();
    for (i, nom) in noms.iter().enumerate() {
        for (s, (serie, v)) in series.iter().enumerate() {
            let val = v.get(i).copied().unwrap_or(0.0);
            if val <= 0.0 {
                // tout vaut zéro : on l'écrit, sinon le graphique a l'air en panne
                if vide && s == 0 {
                    valeurs.push((val, Texte::centre(centre(i), 1.0, "0"), format(0.0)));
                }
                continue;
            }
            let x = centre(i) + large * (s as f64 + 0.5 - k / 2.0);
            let haut = val / max;
            svg += &format!(r#"<rect class="serie{s}" x="{:.2}%" y="{:.2}%" width="{:.2}%" height="{:.2}%"><title>{} — {} : {}</title></rect>"#, (x - large * 0.47) * 100.0, (1.0 - haut) * 100.0, large * 94.0, haut * 100.0, echapper(nom), echapper(serie), format(val));
            boites.push(Barre { centre: x, demi: large * 0.47, sommet: 1.0 - haut });
            valeurs.push((val, Texte::centre(x, 1.0 - haut, &format(val)), format(val)));
        }
    }
    valeurs.sort_by(|a, b| b.0.total_cmp(&a.0));
    let textes: Vec<Texte> = valeurs.iter().map(|v| v.1).collect();
    for ((_, t, texte), l) in valeurs.iter().zip(largeurs(&textes, &boites, (6.0, 6.0), 5.0)) {
        if let Some(classe) = palier(l, MARGES) {
            svg += &format!(r#"<text class="valeur{classe}" x="{:.2}%" y="{:.2}%" dy="-5">{}</text>"#, t.x * 100.0, t.y * 100.0, echapper(texte));
        }
    }
    svg += &etiquettes(noms, &centre, MARGES, 6.0);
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
    let t = crate::langue::t;
    let (c, g, mx, my) = (12.0_f64, 3.0_f64, 42.0_f64, 22.0_f64);
    let semaines = ((NaiveDate::from_ymd_opt(annee, 12, 31).unwrap_or(debut) - origine).num_days() / 7 + 1) as f64;
    let w = mx + semaines * (c + g);
    let h = my + 7.0 * (c + g);
    let mut svg = format!(r#"<svg class="chaleur" viewBox="0 0 {w:.0} {h:.0}" role="img" aria-label="Contributions {annee}, {}">"#, t("jour par jour", "day by day"));
    for (i, j) in [t("lun.", "Mon"), t("mer.", "Wed"), t("ven.", "Fri")].iter().enumerate() {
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

#[cfg(test)]
mod tests {
    use super::*;

    /// (classe, x, y, dx, dy, texte) de chaque texte d'un graphique.
    fn textes(svg: &str) -> Vec<(String, f64, f64, f64, f64, String)> {
        static R: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r#"<text class="([^"]+)" x="([\d.]+)%?" y="([\d.]+)%"(?: dx="(-?[\d.]+)")? dy="(-?[\d.]+)">([^<]*)</text>"#).unwrap());
        R.captures_iter(svg).map(|c| {
            let n = |i: usize| c.get(i).map_or(0.0, |v| v.as_str().parse().unwrap());
            (c[1].to_string(), n(2) / 100.0, n(3) / 100.0, n(4), n(5), c[6].to_string())
        }).collect()
    }

    /// Le texte est-il affiché dans un graphique large de `l` px ? (ce que fait la feuille de styles)
    fn visible(classe: &str, l: f64) -> bool {
        classe.split(' ').find_map(|c| c.strip_prefix('d').and_then(|n| n.parse::<f64>().ok())).is_none_or(|p| l >= p)
    }

    /// Textes affichés à cette largeur, avec leur boîte (gauche, droite, haut, bas) en px.
    fn affiches(textes: &[(String, f64, f64, f64, f64, String)], l: f64, marges: f64) -> Vec<(String, [f64; 4])> {
        let (utile, corps, haut) = (l - marges, if l >= 860.0 { 14.0 } else { 12.0 }, (l * 0.35).clamp(180.0, 340.0) - 58.0);
        textes.iter().filter(|t| visible(&t.0, l)).map(|(classe, x, y, dx, dy, texte)| {
            let large = texte.chars().count() as f64 * corps * 0.6;
            let part = if classe.contains("axe") || classe.contains(" fin") { 1.0 } else if classe.contains(" debut") { 0.0 } else { 0.5 };
            let gauche = x * utile + dx - large * part;
            let bas = y * haut + dy;
            (texte.clone(), [gauche, gauche + large, bas - corps * 0.75, bas])
        }).collect()
    }

    fn aucun_texte_sur_un_autre(svg: &str, marges: f64) {
        let tous = textes(svg);
        // la sonde du navigateur refait ce contrôle avec les vraies polices
        for l in (256..460).step_by(5).chain((460..1300).step_by(35)).map(f64::from) {
            let v = affiches(&tous, l, marges);
            for (i, (a, ra)) in v.iter().enumerate() {
                assert!(ra[0] > -marges && ra[1] < l - marges + 26.0, "« {a} » sort du cadre à {l} px : {ra:?}");
                for (b, rb) in &v[i + 1..] {
                    assert!(ra[1] <= rb[0] || rb[1] <= ra[0] || ra[3] <= rb[2] || rb[3] <= ra[2], "« {a} » touche « {b} » à {l} px : {ra:?} {rb:?}");
                }
            }
        }
    }

    fn annees(de: i32, a: i32) -> Vec<String> {
        (de..=a).map(|x| x.to_string()).collect()
    }

    fn suite(n: usize, graine: u32, max: u32) -> Vec<f64> {
        let mut g = graine;
        (0..n).map(|_| { g = g.wrapping_mul(1_103_515_245).wrapping_add(12345); f64::from((g >> 8) % (max + 1)) }).collect()
    }

    #[test]
    fn barres_sans_textes_superposes() {
        for (n, max) in [(1, 9), (4, 1200), (6, 60), (7, 260), (9, 175), (12, 580), (24, 99), (24, 2400), (30, 40)] {
            for graine in 1..6 {
                let noms = if n == 24 { (0..24).map(|x| x.to_string()).collect() } else { annees(2027 - n as i32, 2026) };
                let une = barres("Essai", &noms, &[("A", suite(n, graine, max))], &|v| format!("{v:.0}")).into_string();
                aucun_texte_sur_un_autre(&une, 18.0);
                let deux = barres("Essai", &noms, &[("A", suite(n, graine, max / 2)), ("B", suite(n, graine + 50, max))], &|v| format!("{v:.0}")).into_string();
                aucun_texte_sur_un_autre(&deux, 18.0);
            }
        }
    }

    #[test]
    fn barres_sur_telephone() {
        let entier = |v: f64| format!("{v:.0}");
        let v = |svg: &str, l: f64| affiches(&textes(svg), l, 18.0).into_iter().map(|t| t.0).collect::<Vec<_>>();
        let neuf = barres("Régates", &annees(2018, 2026), &[("Régates", vec![1., 8., 4., 8., 20., 26., 17., 18., 17.])], &entier).into_string();
        for t in annees(2018, 2026).iter().chain(&["26".to_string(), "20".to_string(), "1".to_string()]) {
            assert!(v(&neuf, 326.0).contains(t), "{t} manque à 390 px");
        }
        assert!(v(&neuf, 256.0).contains(&"2026".to_string()) && v(&neuf, 256.0).contains(&"26".to_string()));
        let heures = barres("Heures", &(0..24).map(|x| x.to_string()).collect::<Vec<_>>(), &[("Commits", suite(24, 3, 90))], &entier).into_string();
        for h in [0, 3, 6, 9, 12, 15, 18, 21] {
            assert!(textes(&heures).iter().any(|t| t.5 == h.to_string() && t.0.starts_with("etiquette") && visible(&t.0, 256.0)), "{h} h manque");
        }
        // tout est écrit sur un ordinateur
        assert_eq!(v(&heures, 1230.0).len(), textes(&heures).len());
    }

    #[test]
    fn zero_partout_s_ecrit() {
        let entier = |v: f64| format!("{v:.0}");
        let valeurs = |v: Vec<f64>| textes(&barres("Essai", &annees(2025, 2026), &[("A", v.clone()), ("B", v)], &entier).into_string()).into_iter().filter(|t| t.0.starts_with("valeur")).map(|t| t.5).collect::<Vec<_>>();
        assert_eq!(valeurs(vec![0.0, 0.0]), ["0", "0"]);
        assert_eq!(valeurs(vec![0.0, 3.0]), ["3", "3"]);
    }

    #[test]
    fn etiquettes_regulieres() {
        let mois: Vec<String> = ["janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.", "déc."].map(String::from).to_vec();
        let svg = textes(&barres("Mois", &mois, &[("A", vec![1.0; 12])], &|v| format!("{v:.0}")).into_string());
        for l in (256..1300).map(f64::from) {
            let vues: Vec<usize> = (0..12).filter(|&i| svg.iter().any(|t| t.5 == mois[i] && visible(&t.0, l))).collect();
            assert!(vues.len() >= 3 && vues.contains(&11) && vues.windows(2).all(|v| v[1] - v[0] == vues[1] - vues[0]), "étiquettes irrégulières à {l} px : {vues:?}");
        }
    }

    #[test]
    fn la_plus_haute_barre_garde_sa_valeur() {
        for graine in 1..20 {
            let s = suite(24, graine, 500);
            let max = s.iter().copied().fold(0.0, f64::max);
            let svg = barres("Essai", &(0..24).map(|x| x.to_string()).collect::<Vec<_>>(), &[("A", s)], &|v| format!("{v:.0}")).into_string();
            assert!(textes(&svg).iter().any(|t| t.0 == "valeur" && t.5 == format!("{max:.0}")), "{max}");
        }
    }

    #[test]
    fn carte_de_chaleur() {
        let jour = |j, m| chrono::NaiveDate::from_ymd_opt(2026, m, j).unwrap();
        let svg = chaleur(&[(jour(1, 1), 1), (jour(24, 12), 8)], 2026).into_string();
        assert_eq!(svg.matches("<rect").count(), 365);
        assert!(svg.contains("lun.") && svg.contains("déc.") && svg.contains("jour par jour"));
        assert!(svg.contains(r#"class="niv1""#) && svg.contains(r#"class="niv4""#));
    }
}
