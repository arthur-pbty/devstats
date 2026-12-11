//! Petits formats partagés par les pages.

use chrono::NaiveDate;

pub fn ordinal(n: u32) -> String {
    if n == 1 { "1er".into() } else { format!("{n}e") }
}

/// 1234567 → « 1 234 567 ».
pub fn milliers(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push('\u{202f}');
        }
        out.push(c);
    }
    out
}

/// 3.456 → « 3,5 ».
pub fn decimal(x: f64, chiffres: usize) -> String {
    format!("{x:.chiffres$}").replace('.', ",")
}

pub fn pct(x: Option<f64>) -> String {
    x.map(|x| format!("{} %", x.round() as i64)).unwrap_or_else(|| "—".into())
}

/// Place relative (0 = premier) → « top 23 % ».
pub fn top(rel: Option<f64>) -> String {
    rel.map(|r| format!("top {} %", ((r * 100.0).round() as i64).max(1))).unwrap_or_else(|| "—".into())
}

pub fn mois(m: u32) -> &'static str {
    ["janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.", "déc."][(m as usize).saturating_sub(1).min(11)]
}

pub fn dates(debut: NaiveDate, fin: NaiveDate) -> String {
    use chrono::Datelike;
    if debut == fin {
        format!("{} {} {}", debut.day(), mois(debut.month()), debut.year())
    } else if debut.month() == fin.month() && debut.year() == fin.year() {
        format!("{}–{} {} {}", debut.day(), fin.day(), mois(fin.month()), fin.year())
    } else {
        format!("{} {} – {} {} {}", debut.day(), mois(debut.month()), fin.day(), mois(fin.month()), fin.year())
    }
}

pub fn pluriel(n: impl Into<u64>, un: &str, plusieurs: &str) -> String {
    let n = n.into();
    format!("{} {}", milliers(n), if n > 1 { plusieurs } else { un })
}

/// Une place « 3e / 16 ».
pub fn place_sur(p: u32, n: u32) -> String {
    format!("{} / {}", ordinal(p), n)
}
