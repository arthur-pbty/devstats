//! Petits formats partagés par les pages.

use chrono::NaiveDate;

pub fn ordinal(n: u32) -> String {
    if crate::langue::en() {
        let suffixe = match (n % 10, n % 100) {
            (_, 11..=13) => "th",
            (1, _) => "st",
            (2, _) => "nd",
            (3, _) => "rd",
            _ => "th",
        };
        return format!("{n}{suffixe}");
    }
    if n == 1 { "1er".into() } else { format!("{n}e") }
}

/// 1234567 → « 1 234 567 » (« 1,234,567 » en anglais).
pub fn milliers(n: u64) -> String {
    let sep = if crate::langue::en() { ',' } else { '\u{202f}' };
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(sep);
        }
        out.push(c);
    }
    out
}

/// 3.456 → « 3,5 ».
pub fn decimal(x: f64, chiffres: usize) -> String {
    let s = format!("{x:.chiffres$}");
    if crate::langue::en() { s } else { s.replace('.', ",") }
}

pub fn pct(x: Option<f64>) -> String {
    x.map(|x| if crate::langue::en() { format!("{}%", x.round() as i64) } else { format!("{} %", x.round() as i64) }).unwrap_or_else(|| "—".into())
}

/// Place relative (0 = premier) → « top 23 % ».
pub fn top(rel: Option<f64>) -> String {
    rel.map(|r| { let n = ((r * 100.0).round() as i64).max(1); if crate::langue::en() { format!("top {n}%") } else { format!("top {n} %") } }).unwrap_or_else(|| "—".into())
}

pub fn mois(m: u32) -> &'static str {
    if crate::langue::en() {
        return ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"][(m as usize).saturating_sub(1).min(11)];
    }
    ["janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.", "déc."][(m as usize).saturating_sub(1).min(11)]
}

pub fn dates(debut: NaiveDate, fin: NaiveDate) -> String {
    use chrono::Datelike;
    if crate::langue::en() {
        return if debut == fin {
            format!("{} {}, {}", mois(debut.month()), debut.day(), debut.year())
        } else if debut.month() == fin.month() && debut.year() == fin.year() {
            format!("{} {}–{}, {}", mois(fin.month()), debut.day(), fin.day(), fin.year())
        } else {
            format!("{} {} – {} {}, {}", mois(debut.month()), debut.day(), mois(fin.month()), fin.day(), fin.year())
        };
    }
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
