# DevStats

[devstats.arthurp.fr](https://devstats.arthurp.fr) : l'activité GitHub de n'importe quel développeur, en chiffres.
On donne un pseudo ou l'URL d'un profil GitHub ; DevStats lit son activité publique et génère un tableau de bord
(statistiques générales, habitudes, langages, dépôts, collaborations, records, progression année après année),
une comparaison entre deux années, un GitHub Wrapped (année ou depuis le début), une story 1080×1920 et des cartes 1080×1080 à partager.

Un binaire Rust (axum, maud) ; données dans SQLite (`/data/devstats.db`). La collecte utilise l'API GraphQL et REST de GitHub
avec un jeton en lecture seule, une requête toutes les 0,5 s au plus, et se met en pause quand il reste moins de 10 % du quota.

```bash
cargo test
GITHUB_TOKEN=… BIND_ADDR=127.0.0.1:8089 DATA_DIR=data cargo run   # http://127.0.0.1:8089
docker compose up -d --build                                       # port 8089, jeton dans .env
```

- `GITHUB_TOKEN` : jeton *fine-grained* sans aucune permission (accès en lecture aux données publiques), ou jeton classique sans scope. Jamais versionné : `.env` est ignoré par git et par Docker.
- `COLLECTE=0` désactive la collecte.
- `/data/exclus.txt` : un pseudo par ligne, profils retirés à la demande (lu au démarrage).
- `/healthz` : `200 ok`, ou `503` si la base ne répond pas ou si GitHub refuse le jeton.

Seules les données publiques sont lues ; ni e-mail, ni localisation, ni biographie ne sont conservés. Les heures des commits
sont affichées en heure de Paris (GitHub ne donne pas le fuseau du développeur). Site non affilié à GitHub.

Polices : DM Sans, DM Mono, Space Grotesk (SIL Open Font License, voir `assets/fonts/LICENSE-FONTS.txt`),
aussi en TTF dans `fonts-ttf/` pour le rendu des images. Conception et plan dans `docs/superpowers/`.
