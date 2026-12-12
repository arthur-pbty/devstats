//! Profil amusant du développeur, déterminé par des règles simples, dans cet ordre :
//! 1. Oiseau de nuit : ≥ 30 % des commits entre 22 h et 5 h (au moins 20 commits datés).
//! 2. Lève-tôt : ≥ 30 % des commits entre 5 h et 9 h (au moins 20 commits datés).
//! 3. Guerrier du week-end : ≥ 40 % des contributions le samedi ou le dimanche (au moins 10).
//! 4. Marathonien : plus longue série ≥ 30 jours.
//! 5. Polyglotte : ≥ 6 langages.
//! 6. Star : ≥ 100 étoiles reçues.
//! 7. Architecte : ≥ 20 dépôts créés sur la période.
//! 8. Contributeur : ≥ 5 projets externes.
//! 9. Régulier : ≥ 100 jours actifs.
//! 10. Explorateur : tous les autres.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Archetype {
    OiseauDeNuit,
    LeveTot,
    GuerrierDuWeekend,
    Marathonien,
    Polyglotte,
    Star,
    Architecte,
    Contributeur,
    Regulier,
    Explorateur,
}

pub struct Indices {
    pub commits_dates: u32,
    pub commits_nuit: u32,
    pub commits_matin: u32,
    pub contributions: u32,
    pub weekend: u32,
    pub serie: u32,
    pub langages: u32,
    pub etoiles: u32,
    pub depots_crees: u32,
    pub projets_externes: u32,
    pub jours_actifs: u32,
}

impl Archetype {
    pub const TOUS: [Archetype; 10] = [
        Archetype::OiseauDeNuit,
        Archetype::LeveTot,
        Archetype::GuerrierDuWeekend,
        Archetype::Marathonien,
        Archetype::Polyglotte,
        Archetype::Star,
        Archetype::Architecte,
        Archetype::Contributeur,
        Archetype::Regulier,
        Archetype::Explorateur,
    ];

    pub fn de(i: &Indices) -> Archetype {
        let part = |n: u32, sur: u32| sur > 0 && n as f64 / sur as f64 >= 0.3;
        if i.commits_dates >= 20 && part(i.commits_nuit, i.commits_dates) {
            Archetype::OiseauDeNuit
        } else if i.commits_dates >= 20 && part(i.commits_matin, i.commits_dates) {
            Archetype::LeveTot
        } else if i.contributions >= 10 && i.weekend as f64 / i.contributions as f64 >= 0.4 {
            Archetype::GuerrierDuWeekend
        } else if i.serie >= 30 {
            Archetype::Marathonien
        } else if i.langages >= 6 {
            Archetype::Polyglotte
        } else if i.etoiles >= 100 {
            Archetype::Star
        } else if i.depots_crees >= 20 {
            Archetype::Architecte
        } else if i.projets_externes >= 5 {
            Archetype::Contributeur
        } else if i.jours_actifs >= 100 {
            Archetype::Regulier
        } else {
            Archetype::Explorateur
        }
    }

    pub fn titre(self) -> &'static str {
        match self {
            Archetype::OiseauDeNuit => crate::langue::t("Oiseau de nuit", "Night owl"),
            Archetype::LeveTot => crate::langue::t("Lève-tôt", "Early bird"),
            Archetype::GuerrierDuWeekend => crate::langue::t("Guerrier du week-end", "Weekend warrior"),
            Archetype::Marathonien => crate::langue::t("Marathonien", "Marathoner"),
            Archetype::Polyglotte => crate::langue::t("Polyglotte", "Polyglot"),
            Archetype::Star => "Star",
            Archetype::Architecte => crate::langue::t("Architecte", "Architect"),
            Archetype::Contributeur => crate::langue::t("Contributeur", "Contributor"),
            Archetype::Regulier => crate::langue::t("Régulier", "Steady"),
            Archetype::Explorateur => crate::langue::t("Explorateur", "Explorer"),
        }
    }

    pub fn phrase(self) -> &'static str {
        match self {
            Archetype::OiseauDeNuit => crate::langue::t("Tes meilleurs commits arrivent quand tout le monde dort.", "Your best commits land while everyone else is asleep."),
            Archetype::LeveTot => crate::langue::t("Le café à peine servi, tu as déjà poussé du code.", "Coffee barely poured and you've already pushed code."),
            Archetype::GuerrierDuWeekend => crate::langue::t("La semaine, c'est pour les autres : ton code vit le week-end.", "Weekdays are for others: your code lives at the weekend."),
            Archetype::Marathonien => crate::langue::t("Jour après jour, sans lâcher : ta série parle pour toi.", "Day after day, never letting go: your streak speaks for you."),
            Archetype::Polyglotte => crate::langue::t("Un langage ne suffit pas : tu les parles presque tous.", "One language isn't enough: you speak almost all of them."),
            Archetype::Star => crate::langue::t("Tes projets brillent : les étoiles s'accumulent.", "Your projects shine: the stars keep piling up."),
            Archetype::Architecte => crate::langue::t("Une idée, un dépôt : tu construis sans arrêt.", "One idea, one repository: you never stop building."),
            Archetype::Contributeur => crate::langue::t("Ton code vit aussi dans les projets des autres.", "Your code also lives in other people's projects."),
            Archetype::Regulier => crate::langue::t("Présent, encore et encore : la régularité est ta force.", "There, again and again: consistency is your strength."),
            Archetype::Explorateur => crate::langue::t("Tu tâtes le terrain, un commit après l'autre.", "You're testing the waters, one commit at a time."),
        }
    }
}
