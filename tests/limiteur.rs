use devstats::http::Limiteur;
use std::time::Duration;

#[tokio::test(start_paused = true)]
async fn limiteur_espace_les_requetes() {
    let l = Limiteur::new(Duration::from_millis(100));
    let debut = tokio::time::Instant::now();
    for _ in 0..3 {
        l.attendre().await;
    }
    assert!(debut.elapsed() >= Duration::from_millis(200));
    assert!(debut.elapsed() < Duration::from_millis(300));
}
