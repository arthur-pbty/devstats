# DevStats — conception

Date : 11 décembre 2026 · Statut : en attente de validation

## Intention

DevStats rend l'activité GitHub de **n'importe quel développeur** accessible, visuelle et amusante à partager.
On retrouve un profil par pseudo ou URL ; DevStats récupère ses données publiques et affiche un tableau de bord
complet, puis un **GitHub Wrapped** (bilan de l'année et bilan « depuis toujours ») à faire défiler et à partager :
une image story 1080×1920 et des cartes individuelles 1080×1080.

C'est le pendant de [SailStats](https://sailstats.arthurp.fr) pour GitHub ; même architecture, même style.

## Objectifs

1. Retrouver un profil par **pseudo** ou par **URL de profil GitHub** (`github.com/<pseudo>`, avec ou sans `https://`, `www.`, `/` final ou chemin de dépôt).
2. Afficher les statistiques demandées : générales, habitudes, langages, dépôts, collaborations, records, comparaison et progression.
3. Générer le Wrapped (année et depuis toujours) : lecteur façon stories, image story, cartes individuelles.
4. Héberger sur le LXC docker du homelab, dans le style du portfolio.

## Non-objectifs (v1)

- Comptes, connexion GitHub des visiteurs, données privées détaillées.
- **Classements entre développeurs et comparaison de deux profils** (Arthur a choisi « le partage seulement »).
- Organisations GitHub (seuls les comptes de type `User` sont acceptés ; une organisation affiche un message clair).
- GitLab, Codeberg, etc.

## Anti-objectifs

- Épuiser le quota GitHub du jeton (5 000 points/heure) ou se faire bloquer : le site entier tomberait.
- Exposer le jeton (jamais dans une page, un journal ou le dépôt).
- Page blanche plusieurs minutes sans savoir ce qui se passe.
- Une story ou une carte qui a l'air cassée (texte qui déborde, police manquante).
- Présenter comme exact un chiffre approximatif : les chiffres estimés sont marqués « ≈ » avec une phrase d'explication.

## Contraintes

- Source : API GitHub, **GraphQL** (`https://api.github.com/graphql`) en priorité, REST si GraphQL ne fournit pas la donnée.
  Le calendrier de contributions n'existe qu'en GraphQL, qui exige un jeton.
- **Jeton** : un jeton *fine-grained* du compte d'Arthur, accès « Public repositories (read-only) », aucune permission.
  Si un champ nécessaire est refusé à ce type de jeton (premier test du plan), on passe à un jeton *classique* **sans aucun scope** (même accès : public seulement). Créé par Arthur ; fourni au conteneur par un fichier `.env` sur le LXC (`GITHUB_TOKEN`), hors dépôt.
- Quota : 5 000 points/heure en GraphQL, 5 000 requêtes/heure en REST. Le collecteur lit `rateLimit` et s'arrête avant 10 % restants (reprise à la réinitialisation).
- Hôte : LXC docker 200. Image construite sur la workstation (podman), envoyée par `save | load`, comme SailStats.
- Rust, pile de SailStats : Axum 0.8, Maud, Tokio, reqwest (rustls), rusqlite (bundled), resvg, binaire unique, image distroless.

## Approches envisagées

| | Approche | Bilan |
|---|---|---|
| **1 (retenue)** | Architecture de SailStats : pages rendues par le serveur, collecte à la demande en tâche de fond avec progression en direct, cache SQLite, images dessinées par le serveur (SVG → PNG avec resvg). | Éprouvé ; jeton gardé côté serveur ; requêtes partagées et mises en cache ; réutilise le code de SailStats. |
| 2 | Tout dans le navigateur, API GitHub appelée par le visiteur. | Sans jeton : 60 requêtes/heure, pas de calendrier. Avec : jeton public. Écarté. |
| 3 | Statistiques précalculées pour une liste fixe de profils. | Ne répond pas à « n'importe quel développeur ». Écarté. |

Arthur a choisi **1**.

## Données GitHub (vérifié le 11 décembre 2026)

| Besoin | Source |
|---|---|
| Identité | GraphQL `user(login)` : `login`, `name`, `avatarUrl`, `createdAt`, `__typename` ; `contributionsCollection.contributionYears` |
| Calendrier et totaux d'une année | `contributionsCollection(from, to)` : `contributionCalendar.weeks.contributionDays{date, contributionCount}`, `totalCommitContributions`, `totalPullRequestContributions`, `totalIssueContributions`, `totalPullRequestReviewContributions`, `restrictedContributionsCount`, `commitContributionsByRepository(maxRepositories:100)` (dépôt, langage principal, nombre de commits) |
| Dépôts publics possédés | `repositories(ownerAffiliations: OWNER, privacy: PUBLIC)` paginé : nom, `isFork`, `isArchived`, `stargazerCount`, `forkCount`, `createdAt`, `pushedAt`, `primaryLanguage`, `languages(first:10){size, name}`, total des commits de la branche par défaut |
| Totaux | `pullRequests(states: OPEN / MERGED).totalCount`, `issues.totalCount`, `repositoriesContributedTo(contributionTypes:[COMMIT, PULL_REQUEST]).totalCount` |
| PR fusionnées sur des projets externes | REST `search/issues?q=author:<login>+type:pr+is:merged+-user:<login>` (nombre et dépôts) |
| Heures des commits | `history(author:{id})` paginé des dépôts où il a commité, **toutes années confondues** (300 commits au plus par dépôt, 3 000 au total, les plus récents d'abord) : `authoredDate` (**en UTC**, le fuseau du développeur est perdu). La vue d'une année filtre ces commits par date ; si l'année en a moins de 20, l'heure préférée n'est pas affichée. |
| Collaborateurs | REST `repos/{o}/{r}/contributors` (100 premiers) des dépôts où il a commité, bots exclus. Non filtrable par période : les collaborateurs sont une statistique « depuis toujours ». Pour une année, l'écran collaborations montre les projets externes et les PR externes fusionnées de cette année. |

Le nombre de requêtes par profil dépend de sa taille : ~20 à ~150. Plusieurs dépôts sont regroupés dans une même requête GraphQL (alias).

## Définitions des statistiques

« Contribution » = ce que compte le calendrier GitHub (commits, PR, issues, revues, y compris privées si le profil le montre).
Les jours sont ceux du calendrier GitHub.

**Générales** : contributions totales (somme des calendriers de toutes les années), commits accessibles (somme de `totalCommitContributions`), dépôts publics, dépôts auxquels il a contribué, étoiles reçues et forks (sur ses dépôts publics non forkés), PR ouvertes et fusionnées, issues créées, jours actifs (jours ≥ 1 contribution), plus longue série, moyenne par jour (contributions ÷ jours depuis la première contribution), année la plus productive.

**Habitudes** : jour de la semaine le plus actif (contributions totales par jour de semaine), heure la plus active (**≈**, d'après les heures des commits, affichée en heure de Paris), mois le plus productif (mois d'une année précise) et mois préféré (janvier…décembre cumulés), contributions le week-end (nombre et %), plus grosse journée, répartition par jour et par mois (graphiques), carte de chaleur annuelle (comme sur GitHub), évolution par année.

**Langages** : langage le plus utilisé, répartition en % (octets des dépôts possédés non forkés), nombre de langages, langage le plus utilisé par année (commits de l'année × langage principal du dépôt), évolution (barres empilées par année), langage dominant de chaque dépôt, langages récemment découverts (apparus pour la première fois l'an dernier ou cette année). Les langages de balisage/configuration (HTML, CSS, Dockerfile, Makefile, Shell…) comptent mais un réglage permet de ne pas les mettre en avant dans le Wrapped : à décider par le constructeur, signalé.

**Dépôts** : liste filtrable (langage, archivé, fork) de tous les dépôts publics avec étoiles, forks, langage, dates ; dépôt le plus étoilé, le plus actif (le plus de commits de l'utilisateur), le plus forké, nombre d'archivés, projet ayant reçu le plus de contributions (total des commits de la branche par défaut), répartition par langage, premier dépôt créé.

**Collaborations** : développeurs avec qui il a collaboré (**≈** : contributeurs distincts des dépôts où il a commité), projets externes (dépôts d'autres comptes où il a commité ou ouvert une PR), PR fusionnées sur des projets externes, collaborateur le plus fréquent (présent dans le plus de dépôts en commun, puis le plus de commits), dépôts d'autres développeurs auxquels il a participé.

**Records** : plus grosse journée, plus longue série, dépôt le plus étoilé, année et mois les plus productifs, plus ancien dépôt encore disponible.

**Comparaison et progression** : sélecteur « année A contre année B » (contributions, commits, PR, jours actifs, série, langage favori, dépôts créés), évolution des contributions et du nombre de dépôts par année, évolution des langages, % de progression d'une année sur l'autre, comparaison de périodes (cette année jusqu'à aujourd'hui contre la même période l'an dernier).

**Bonus (ma proposition)** : archétype amusant par règles simples (« Oiseau de nuit », « Guerrier du week-end », « Marathonien » — longue série, « Polyglotte », « Architecte » — beaucoup de dépôts, « Star » — étoiles…).

## Architecture

Un binaire `devstats` :

- **Serveur web** Axum, pages Maud, assets embarqués, `/healthz`.
- **File de collecte** : une tâche Tokio, un profil à la fois, limiteur (≥ 0,5 s entre deux requêtes GitHub), garde de quota. Plusieurs visiteurs : mis en file, position affichée.
- **SQLite** `/data/devstats.db` : `profil(login, json, maj_le, etat)`, `annee(login, annee, json)` (calendrier et totaux), `depot(nom_complet, json)` (partagé entre profils), `heures(login, json)`, `collab(login, json)`.
- **Statistiques** calculées à la volée.
- **Images** : gabarits SVG → PNG (resvg, polices du portfolio), cache disque par (login, période, carte, date de mise à jour).

### Collecte en deux temps

1. **Rapide** (quelques secondes) : identité, calendriers et totaux de chaque année, dépôts possédés. Suffit pour les stats générales, habitudes (sauf heure), langages, dépôts, records et progression. La page s'affiche.
2. **Détaillée** (jusqu'à une ou deux minutes) : heures des commits, collaborateurs, PR externes. Les blocs concernés montrent « en cours… » puis se remplissent (la page interroge `/u/{login}/etat` toutes les 2 s).

### Fraîcheur et garde-fous

- Profil de plus de 24 h : mis à jour à la visite (seules l'année en cours et la précédente sont redemandées, les dépôts aussi).
- Bouton « Mettre à jour » : une fois par heure et par profil.
- Au plus 10 nouveaux profils par heure et par IP (`X-Forwarded-For` posé par Caddy), file plafonnée à 50.
- Très gros comptes : au plus 300 dépôts possédés (les plus étoilés et récents) et 100 dépôts pour les heures et collaborateurs ; signalé sur la page.
- Pseudo inconnu : « Aucun compte GitHub à ce nom » ; organisation : « DevStats ne gère que les comptes personnels ».
- Au redémarrage, les collectes interrompues reprennent.

## Pages

| URL | Contenu |
|---|---|
| `/` | Présentation, champ unique (pseudo ou URL), exemples. |
| `/recherche?q=…` | Extrait le pseudo et redirige vers `/u/{login}` ; sinon message d'erreur sur l'accueil. |
| `/u/{login}` | Tableau de bord « depuis toujours », sélecteur d'année, boutons Wrapped. Pseudo en minuscules dans l'URL (redirection 301). |
| `/u/{login}/annee/{a}` | Tableau de bord d'une année. |
| `/u/{login}/comparer?a=…&b=…` | Comparaison de deux années. |
| `/u/{login}/wrapped/{a\|total}` | Wrapped plein écran. |
| `/u/{login}/story/{a\|total}.png` | Image 1080×1920 (aussi `og:image`). |
| `/u/{login}/carte/{cle}/{a\|total}.png` | Carte 1080×1080. |
| `/u/{login}/etat` | JSON d'avancement. |
| `/a-propos`, `/healthz`, `/robots.txt`, `/sitemap.xml`, `/favicon.svg` | Comme SailStats. `/healthz` : 503 si la base ne répond pas, si le jeton est refusé ou si GitHub est injoignable depuis plus de 24 h. |

## Wrapped

Même lecteur que SailStats (barres de progression, avance automatique ~6 s, toucher gauche/droite, pause à l'appui long, clavier, partage Web Share avec le PNG). Un écran n'apparaît que si sa donnée existe.

Année {a} : intro (avatar, pseudo) · contributions (+ comparaison avec l'année d'avant) · jours actifs et plus longue série · jour et heure préférés · plus grosse journée · langage de l'année (+ découvertes) · dépôt star et dépôt le plus actif · collaborations · archétype · récapitulatif (aperçu de la story, Partager, Télécharger, et la galerie des cartes).

Depuis toujours : même mécanique (première contribution, années, total, année record, langages au fil du temps, étoiles totales).

## Image story (1080×1920)

Pseudo (et nom), période, avatar (rond, récupéré sur `avatars.githubusercontent.com` et mis en cache), contributions, langage préféré, dépôts, étoiles, record de contributions en un jour, année la plus productive, plus longue série, archétype, mini carte de chaleur de l'année, pied de page `devstats.arthurp.fr`.

## Cartes individuelles (1080×1080)

Une statistique par carte, avec pseudo et période : contributions, langage préféré (avec répartition), plus longue série, plus grosse journée, étoiles, heure et jour préférés, année record, carte de chaleur. Galerie sur la page du profil et à la fin du Wrapped, chacune téléchargeable et partageable.

## Style

Thème du portfolio repris de SailStats (papier, encre, bleu, corail, menthe, jaune, brume ; DM Sans, DM Mono, Space Grotesk). Marque « DEV**STATS.** ». Carte de chaleur aux couleurs du thème (pas le vert GitHub). Responsive mobile d'abord. Bloc « Mes sites » commun.

## Vie privée

- Données publiques uniquement ; pas d'e-mail, pas de localisation, pas de bio stockés.
- Profils en `noindex`, exclus du sitemap ; `robots.txt` interdit `/u/` (les robots déclencheraient des collectes).
- Retrait sur demande : `/data/exclus.txt` (un pseudo par ligne), page « À propos » avec contact.

## Hébergement

| | |
|---|---|
| URL | `devstats.arthurp.fr` (public) |
| Conteneur | `devstats` sur le LXC docker, port **8089** |
| Dossier | `/opt/devstats/` (clone du dépôt + `.env` avec le jeton) |
| Code | `github.com/arthur-pbty/devstats` (public) |
| Données | volume `devstats-data` → `/data` |

Intégration comme SailStats : Caddy (avec `BingSiteAuth.xml`), Pi-hole, CNAME OVH, Uptime Kuma, référencement Google et Bing, fiche `programme/devstats.md`, lien dans « Mes sites » des autres sites.

## Tests

- Parsing : réponses GraphQL et REST réelles enregistrées en fixtures (profil d'Arthur, une organisation, un pseudo inconnu).
- Statistiques : cas construits (séries à cheval sur deux années, années bissextiles, jours sans activité, conversion UTC → Paris au changement d'heure).
- Collecte : faux client HTTP (limiteur, garde de quota, reprise, 404, 401).
- Images : rendu sans erreur avec pseudos et noms de dépôts très longs ; vérification visuelle.
- Recette avec `arthur-pbty`, chiffres comparés à la page GitHub.

## Décisions de relecture

- **Code de SailStats : copié**, pas mis en commun. SailStats n'est pas modifié ; les deux applis peuvent diverger.
- **Déploiement et intégration** (Caddy, Pi-hole, CNAME OVH, Uptime Kuma, Search Console, Bing, fiche homelab, lien dans « Mes sites » des autres sites) : **exécutés** dans le plan, comme pour SailStats, une fois le jeton fourni par Arthur.

## Laissé au constructeur

Découpage des modules, schéma SQL exact, requêtes GraphQL exactes, règles des archétypes, liste des langages « de balisage », animations, textes.
