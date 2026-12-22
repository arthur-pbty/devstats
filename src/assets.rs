//! Fichiers statiques embarqués dans le binaire (CSS, JS, polices, Leaflet).

use axum::{
    body::Body,
    extract::Path,
    http::{header, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
};
use include_dir::{include_dir, Dir};

static ASSETS: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/assets");

/// Type MIME avec jeu de caractères pour les formats texte.
pub fn mime(path: &str) -> String {
    if path.ends_with(".woff2") {
        return "font/woff2".into();
    }
    let raw = mime_guess::from_path(path).first_or_octet_stream();
    match raw.essence_str() {
        "text/css" | "text/javascript" | "application/javascript" | "text/plain" => {
            format!("{}; charset=utf-8", raw.essence_str())
        }
        other => other.to_owned(),
    }
}

pub async fn servir(Path(path): Path<String>) -> Response {
    let Some(file) = ASSETS.get_file(&path) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let mut r = Response::new(Body::from(file.contents()));
    let h = r.headers_mut();
    h.insert(header::CONTENT_TYPE, HeaderValue::from_str(&mime(&path)).expect("mime valide"));
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("public, max-age=31536000, immutable"));
    r
}

/// Empreinte courte (FNV-1a 64 bits) d'un contenu, pour changer l'URL quand il change.
pub fn empreinte(octets: &[u8]) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in octets {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{:08x}", h >> 32)
}

/// URL d'un fichier statique avec son empreinte : `/assets/css/site.css?v=1a2b3c4d`.
pub fn url(path: &str) -> String {
    match ASSETS.get_file(path) {
        Some(f) => format!("/assets/{path}?v={}", empreinte(f.contents())),
        None => format!("/assets/{path}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Une police préchargée doit avoir la même adresse dans la CSS, sinon elle est téléchargée deux fois.
    #[test]
    fn polices_a_la_meme_adresse_dans_la_css() {
        let mut vues = 0;
        for f in ASSETS.get_dir("css").expect("dossier css").files() {
            for bout in f.contents_utf8().expect("css en UTF-8").split("url(/assets/").skip(1) {
                let adresse = bout.split(')').next().expect("parenthèse fermante");
                let chemin = adresse.split('?').next().expect("chemin");
                assert_eq!(format!("/assets/{adresse}"), url(chemin), "dans {}", f.path().display());
                vues += 1;
            }
        }
        assert!(vues >= 4, "polices introuvables dans la CSS");
    }
}
