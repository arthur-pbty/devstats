# DevStats

[devstats.arthurp.fr](https://devstats.arthurp.fr) : l'activité GitHub de n'importe quel développeur, en chiffres. On donne un pseudo ou l'adresse d'un profil GitHub ; DevStats lit son activité publique et en tire un tableau de bord et un Wrapped à partager.

## Fonctionnalités

- Tableau de bord : statistiques générales, habitudes (jours, heures, mois), langages, dépôts, collaborations, records et progression année après année.
- Comparaison de deux années.
- GitHub Wrapped (une année ou depuis le début), story 1080×1920 et cartes carrées 1080×1080 générées côté serveur.
- Collecte en file d'attente avec suivi en direct ; un profil est mis à jour quand il a plus de 24 heures.
- Seules les données publiques sont lues : ni e-mail, ni localisation, ni biographie ne sont conservés. Les pages de profil ne sont pas référencées. Site non affilié à GitHub.

## Langues

Le français est à la racine, l'anglais sous `/en/` : toutes les pages (accueil, profils `/en/u/<pseudo>`, Wrapped, stories et cartes, À propos, `/en/legal-notice`, `/en/privacy`) existent dans les deux langues. Un middleware retire le préfixe `/en` avant le routage et fixe la langue de la requête (`src/langue.rs`) ; les gabarits appellent `t("français", "english")`. Nombres, dates, mois et ordinaux suivent la langue ; les images générées sont mises en cache séparément pour chaque langue. Chaque page indique ses deux versions (`hreflang`), envoie `Content-Language` et propose un bouton FR/EN ; un bandeau suggère l'autre langue selon le navigateur, sans redirection (`lang-hint-dismissed` dans le stockage local).

## Organisation

- `src/` : serveur Axum (`web/`), gabarits Maud, collecte GitHub (`collecte.rs`, `github.rs`), base SQLite (`db.rs`), statistiques (`stats/`), images (`images.rs`, rendu SVG → PNG), langue (`langue.rs`).
- `assets/` : CSS, JavaScript, polices et images de partage, embarqués dans le binaire. `fonts-ttf/` : les mêmes polices en TTF pour le rendu des images.
- `tests/` : collecte, base, analyse GitHub, statistiques, pages, Wrapped, images et langues (avec fixtures réelles).
- `docs/superpowers/` : conception et plans.

## Configuration

| Variable | Rôle |
| --- | --- |
| `GITHUB_TOKEN` | jeton *fine-grained* sans permission (lecture des données publiques) ou jeton classique sans scope. Jamais versionné : `.env` est ignoré par git et par Docker |
| `DATA_DIR` | dossier de la base `devstats.db`, des avatars et des images (défaut `/data`) |
| `COLLECTE` | `0` pour désactiver la collecte |
| `BIND_ADDR` | adresse d'écoute (défaut `0.0.0.0:8080`) |

`/data/exclus.txt` liste les profils retirés à la demande (un pseudo par ligne, lu au démarrage). `/healthz` répond `200 ok`, ou `503` si la base ne répond pas ou si GitHub refuse le jeton. La collecte fait au plus une requête toutes les 0,5 s et se met en pause quand il reste moins de 10 % du quota.

## Développer

```bash
GITHUB_TOKEN=… BIND_ADDR=127.0.0.1:8089 DATA_DIR=data cargo run   # http://127.0.0.1:8089
cargo test
```

## Déployer

```bash
docker compose up -d --build   # port 8089, jeton dans .env
```

## Polices

DM Sans, DM Mono et Space Grotesk, sous licence SIL Open Font License (voir `assets/fonts/LICENSE-FONTS.txt`).
