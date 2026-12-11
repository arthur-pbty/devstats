//! devstats.arthurp.fr : l'activité GitHub de n'importe quel développeur.

pub mod assets;
pub mod http;
pub mod web;

pub use web::{app, AppState};

pub const SITE: &str = "https://devstats.arthurp.fr";
