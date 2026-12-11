mod commun;
use commun::*;
use devstats::images::{carte_svg, png, story_svg, tronquer, CARTES};
use devstats::model::{EtatCollecte, Profil};
use devstats::stats::{tableau, Donnees, Periode};
use devstats::{app, AppState};

fn taille(o: &[u8]) -> (u32, u32) {
    let d = png::Decoder::new(std::io::Cursor::new(o.to_vec()));
    let r = d.read_info().unwrap();
    (r.info().width, r.info().height)
}

fn auj() -> chrono::NaiveDate {
    chrono::NaiveDate::from_ymd_opt(2026, 12, 11).unwrap()
}

#[test]
fn story_et_cartes_aux_bonnes_tailles() {
    let s = AppState::test();
    remplir(&s.db, EtatCollecte::Pret, true);
    let p = s.db.profil("arthur-pbty").unwrap();
    let (a, d, det) = (s.db.annees("arthur-pbty"), s.db.depots("arthur-pbty"), s.db.detail("arthur-pbty"));
    let dn = Donnees { profil: &p, annees: &a, depots: &d, detail: det.as_ref(), aujourdhui: auj() };
    let t = tableau(&dn, Periode::Annee(2026));
    let svg = story_svg(&p, &t, Periode::Annee(2026), &a, None);
    assert!(svg.contains("@arthur-pbty") && svg.contains("427"));
    assert!(svg.contains(">AR<"), "initiales sans avatar");
    assert_eq!(taille(&png(&svg).unwrap()), (1080, 1920));
    for c in CARTES {
        let svg = carte_svg(c, &p, &t, Periode::Annee(2026), &a).unwrap_or_else(|| panic!("carte {c}"));
        assert_eq!(taille(&png(&svg).unwrap()), (1080, 1080), "carte {c}");
    }
    assert!(carte_svg("inconnue", &p, &t, Periode::Annee(2026), &a).is_none());
}

#[test]
fn compte_vide_et_textes_longs() {
    let mut p = Profil::nouveau("a23456789012345678901234567890123456789");
    p.etat = EtatCollecte::Pret;
    let dn = Donnees { profil: &p, annees: &[], depots: &[], detail: None, aujourdhui: auj() };
    let t = tableau(&dn, Periode::Total);
    let svg = story_svg(&p, &t, Periode::Total, &[], None);
    assert!(svg.contains('…'), "pseudo de 39 caractères tronqué");
    assert_eq!(taille(&png(&svg).unwrap()), (1080, 1920));
    for c in ["contributions", "langage", "serie", "journee", "etoiles", "chaleur"] {
        assert!(carte_svg(c, &p, &t, Periode::Total, &[]).is_none(), "carte {c} sans donnée");
    }
    assert_eq!(tronquer("un-nom-de-depot-vraiment-tres-long", 12), "un-nom-de-d…");
}

#[test]
fn avatar_integre() {
    let mut p = Profil::nouveau("x");
    p.etat = EtatCollecte::Pret;
    let dn = Donnees { profil: &p, annees: &[], depots: &[], detail: None, aujourdhui: auj() };
    let t = tableau(&dn, Periode::Total);
    // PNG 1×1 valide
    let mut o = vec![];
    {
        let mut e = png::Encoder::new(&mut o, 1, 1);
        e.set_color(png::ColorType::Rgb);
        e.write_header().unwrap().write_image_data(&[200, 30, 30]).unwrap();
    }
    let svg = story_svg(&p, &t, Periode::Total, &[], Some(&o));
    assert!(svg.contains("data:image/png;base64,"));
    assert_eq!(taille(&png(&svg).unwrap()), (1080, 1920));
}

#[tokio::test]
async fn routes_et_cache() {
    let dir = std::env::temp_dir().join(format!("devstats-images-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut s = AppState::test();
    s.data_dir = dir.clone();
    remplir(&s.db, EtatCollecte::Pret, true);
    let a = app(s);
    let (statut, ct, _) = get(&a, "/u/arthur-pbty/story/2026.png").await;
    assert_eq!((statut, ct.as_str()), (200, "image/png"));
    assert!(std::fs::read_dir(dir.join("images")).unwrap().count() >= 1, "mise en cache sur disque");
    assert_eq!(get(&a, "/u/arthur-pbty/story/total.png").await.0, 200);
    assert_eq!(get(&a, "/u/arthur-pbty/carte/2026/langage.png").await.0, 200);
    assert_eq!(get(&a, "/u/arthur-pbty/carte/2026/inconnue.png").await.0, 404);
    assert_eq!(get(&a, "/u/arthur-pbty/story/1999.png").await.0, 404);
    let _ = std::fs::remove_dir_all(&dir);
}
