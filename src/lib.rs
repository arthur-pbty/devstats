//! devstats.arthurp.fr : l'activité GitHub de n'importe quel développeur.

pub mod assets;
pub mod collecte;
pub mod db;
pub mod github;
pub mod model;
pub mod recherche;
pub mod stats;
pub mod http;
pub mod images;
pub mod langue;
pub mod web;

pub use web::{app, AppState};

pub const SITE: &str = "https://devstats.arthurp.fr";
