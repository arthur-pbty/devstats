//! Calculs sur le calendrier de contributions et les heures des commits.

use chrono::{DateTime, Datelike, NaiveDate, Timelike, Utc, Weekday};
use chrono_tz::Europe::Paris;

/// Plus longue suite de jours consécutifs avec au moins une contribution, et ses bornes.
/// Les jours absents de la liste comptent comme inactifs.
pub fn serie_max(jours: &[(NaiveDate, u32)]) -> (u32, Option<(NaiveDate, NaiveDate)>) {
    let mut actifs: Vec<NaiveDate> = jours.iter().filter(|(_, n)| *n > 0).map(|(d, _)| *d).collect();
    actifs.sort();
    actifs.dedup();
    let (mut meilleur, mut bornes) = (0u32, None);
    let mut debut = None;
    let mut long = 0u32;
    let mut prec: Option<NaiveDate> = None;
    for d in actifs {
        if prec.and_then(|p| p.succ_opt()) == Some(d) {
            long += 1;
        } else {
            long = 1;
            debut = Some(d);
        }
        if long > meilleur {
            meilleur = long;
            bornes = debut.map(|b| (b, d));
        }
        prec = Some(d);
    }
    (meilleur, bornes)
}

/// Jour de la semaine et heure (0–23) à Paris.
pub fn heure_paris(t: DateTime<Utc>) -> (Weekday, u32) {
    let l = t.with_timezone(&Paris);
    (l.weekday(), l.hour())
}

/// Année (à Paris) d'un instant.
pub fn annee_paris(t: DateTime<Utc>) -> i32 {
    t.with_timezone(&Paris).year()
}

pub const JOURS: [&str; 7] = ["lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi", "dimanche"];
pub const MOIS: [&str; 12] = ["janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août", "septembre", "octobre", "novembre", "décembre"];

pub fn nom_jour(w: Weekday) -> &'static str {
    JOURS[w.num_days_from_monday() as usize]
}
