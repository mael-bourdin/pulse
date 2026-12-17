# PULSE V1 – Coach & Challenges

Premier incrément du programme PULSE de HealthAI Coach (MSPR TPRE501, bloc 1 CDA). Les utilisateurs gèrent leurs préférences, leurs objectifs, leurs défis et suivent leur progression ; les administrateurs fonctionnels gèrent les défis. Application web responsive, avec une app desktop Tauri en option.

Les spécifications dans [spec/](spec/) font foi : commencer par [spec/README.md](spec/README.md).

## Stack

- API PULSE : Rust, Axum 0.8, sqlx 0.8, PostgreSQL 16
- Simulateur d'authentification (contrat HAC-API-001) : Rust, Axum 0.8
- Front : React 19, Vite, TypeScript, TanStack Query
- Desktop : Tauri 2

Composants, flux d'une requête et configuration : [spec/architecture.md](spec/architecture.md).

## Prérequis (macOS)

- Rust via [rustup](https://rustup.rs) : la version est figée par `rust-toolchain.toml` et s'installe toute seule ;
- Node 22 et pnpm (`corepack enable`) ;
- PostgreSQL 16 : [Postgres.app](https://postgresapp.com) ou `brew install postgresql@16`, démarré ;
- pour `make check` : `cargo install --locked cargo-deny` et `brew install gitleaks`.

Pas de Docker (ADR-18).

## Installation et lancement

```bash
git clone https://github.com/mael-bourdin/pulse.git && cd pulse
make setup   # .env, hook Git, base locale, migrations, dépendances du front
make seed    # charge les données fictives HAC-DATA-001 (à relancer avant chaque démo)
make dev     # simulateur :8081 + API :8080 + Vite :5173, Ctrl+C arrête tout
```

Ouvrir http://localhost:5173. Vite redirige `/api` vers l'API : même origine pour le navigateur, donc le cookie de session fonctionne.

`make setup` crée `.env` depuis `.env.example` (aucun secret réel) et y ajoute un jeton de pilotage du simulateur propre au poste.

| Commande | Effet |
|---|---|
| `make auth-down` / `make auth-up` | Le simulateur répond 503, puis revient, sans redémarrer (REC-04) |
| `make seed-remote` | Recharge les données de la base en ligne, après confirmation (`.env.production`, ou `.env.staging` avec `ENV=staging`, jamais versionnés) |
| `make auth-down-remote ENV=staging` / `make auth-up-remote ENV=staging` | Le 503 sur la version en ligne (ou `ENV=production`), via `railway ssh` : CLI connectée au projet, `railway ssh keys add` fait une fois |
| `make desktop` | App desktop Tauri (macOS) : une fenêtre qui charge `PULSE_URL`, `http://localhost:5173` par défaut |
| `make test` | Tests unitaires, de contrat et d'intégration (PostgreSQL local requis) |
| `make check` | Miroir local de la CI : format, clippy, `cargo deny`, front, gitleaks, tests |
| `make` | Liste de toutes les commandes |

## Comptes de démonstration (HAC-DATA-001, données fictives)

| Compte | Mot de passe | Rôle / état | Scénario |
|---|---|---|---|
| alex.martin@demo.healthaicoach.fr | `DemoPassword!` | USER, ACTIVE | REC-01, 05–10, 12 |
| samira.benali@demo.healthaicoach.fr | `DemoPassword!` | USER, ACTIVE | – |
| thomas.roy@demo.healthaicoach.fr | `DemoPassword!` | USER, **DISABLED** | REC-03 (403) |
| lea.bernard@demo.healthaicoach.fr | `AdminDemo!` | FUNCTIONAL_ADMIN | REC-11, 13 |

Ce sont des identifiants de démonstration fournis par le dossier projet. Le simulateur ne les stocke qu'**hachés (Argon2id)** dans `crates/auth-simulator/data/users.json` et ne les renvoie jamais.

## Organisation du dépôt

```
crates/pulse-domain/    règles métier, sans web ni base
crates/pulse-api/       API Axum : routes, session, droits, accès base, client d'auth
crates/auth-simulator/  simulateur du service d'authentification (HAC-API-001)
apps/web/               front React
migrations/             schéma PostgreSQL (sqlx)
data/hac-data-001/      données fictives chargées par make seed
spec/                   spécifications, décisions et traçabilité
```

## Conventions

Détail dans [spec/workflow.md](spec/workflow.md) ; consignes des agents IA dans [AGENTS.md](AGENTS.md).

- **Branches** : `main` = version livrée, `develop` = intégration. Une carte Trello = une branche courte depuis `develop` = une PR. Personne ne pousse sur `main` ni sur `develop`.
- **PR** : relue et approuvée par un autre membre, CI verte (`rust`, `web`, `secrets`, `pr-title`). Squash vers `develop`, merge commit vers `main`.
- **Titres** : convention Angular, en français ; `feat` et `fix` finissent par l'identifiant de spec, par exemple `feat(goals): suspendre un objectif [F3-R07]`.
- **Tests** : chaque test porte l'identifiant du critère qu'il vérifie (`acc_goal_06_…`) ; `spec/traceability.md` est mis à jour dans la même PR.
- **Sécurité** : aucun secret dans le dépôt ; les droits se vérifient dans l'API ; l'identité vient uniquement du service d'auth.
- **Hook Git** : `make setup` active `.githooks/commit-msg`, qui retire les lignes de co-auteur IA (ADR-26).

## Note technique (L5)

Résumé pour le jury. Le détail fait foi dans [spec/](spec/) : chaque point renvoie à sa source.

### Architecture

- **Un monolithe modulaire** `pulse-api` sert l'API `/api/v1` et le site React compilé, sur la même origine. Il est découpé en modules par domaine. Les règles métier sont dans `pulse-domain`, une bibliothèque sans E/S, testée sans base ([architecture.md](spec/architecture.md)).
- **Un service séparé**, `auth-simulator`, joue le service central d'authentification de HealthAI Coach, auquel l'équipe n'a pas accès. Il respecte à la lettre le contrat HAC-API-001 ([auth.openapi.yaml](spec/api/auth.openapi.yaml)).
- **PostgreSQL 16** est propre à PULSE, distinct de la base historique : PULSE n'en lit ni n'en modifie aucun composant (ACC-GEN-05).
- **Hébergement** : Railway pour les deux services (le simulateur sur le réseau privé seulement) et Neon pour la base ([hosting.md](spec/hosting.md)).

### Intégration de l'authentification

```mermaid
sequenceDiagram
  participant N as Navigateur
  participant P as pulse-api
  participant A as Service d'auth (simulateur)
  N->>P: POST /api/v1/session {email, password}
  P->>A: POST /api/v1/auth/login
  A-->>P: 200 {userId, role, accessToken, expiresIn…}
  P-->>N: 200 {user} + cookie pulse_session (HttpOnly, SameSite=Strict)
  N->>P: GET /api/v1/me/… (cookie)
  P->>A: GET /api/v1/auth/me (Bearer jeton), à chaque requête
  A-->>P: 200 identité et rôle
  P-->>N: réponse, ou 401 / 403 / 503 maîtrisés
```

- **Un seul point de contact** : le module `auth_client` est le seul à appeler le service, par HTTP, à l'URL `AUTH_SERVICE_URL`, avec un délai maximal de 3 s. Un test le vérifie : aucun autre fichier n'utilise `reqwest` ni `/api/v1/auth` (ACC-AUTH-10, ACC-QUAL-02). `pulse-api` ne dépend pas du code du simulateur, et la CI le contrôle.
- **Réponses du service validées** : JSON illisible, champ manquant, `tokenType` différent de `Bearer`, `expiresIn` ≤ 0, statut imprévu, délai dépassé ou connexion refusée donnent 503 `AUTH_UNAVAILABLE`, jamais un plantage ni un faux refus d'identifiants. Un rôle inconnu donne 403 (F1-R23, ACC-SEC-05).
- **Identité vérifiée à chaque requête** : le cookie ne contient que le jeton opaque. `/me` est appelé une fois par requête, sans cache, et l'identité et le rôle ne viennent que de lui (F1-R25). Sans cookie, l'API répond 401 sans appeler le service : un premier visiteur ne voit jamais « service indisponible ».
- **Remplacer le simulateur par le service réel** demande seulement de changer `AUTH_SERVICE_URL` et de ne plus déployer le simulateur. Ni les routes ni la logique métier ne bougent ([architecture.md](spec/architecture.md) → Remplacer le simulateur).
- **Démontrer le 503** : `AUTH_SIM_UNAVAILABLE=true` au démarrage, ou `POST /__control/availability`, protégé par `AUTH_SIM_CONTROL_TOKEN`, sans redémarrage (ADR-15, REC-04).

### Sécurité

Analyse complète : [security.md](spec/security.md). L'essentiel :

| Risque | Parade |
|---|---|
| Vol de session par XSS | Jeton dans un cookie `HttpOnly`, jamais lisible en JavaScript ; CSP stricte (`default-src 'self'`) |
| Requête forgée depuis un autre site (CSRF) | `SameSite=Strict`, `Origin` vérifié sur les écritures (403 avant tout appel au service), `Content-Type: application/json` exigé sur les écritures avec corps (ADR-11) |
| Accès hors de son rôle | Contrôle **côté API** par une couche posée sur chaque groupe de routes : USER seulement sur `/me/*`, FUNCTIONAL_ADMIN seulement sur `/admin/*` (ADR-27). La garde de l'interface n'est qu'un confort |
| Deviner si un compte existe | Même 401 et même temps de réponse que l'adresse existe ou non (haché factice) ; limite par IP, jamais par e-mail |
| Force brute | 5 essais par minute et par IP sur la connexion. Derrière Railway, l'IP est lue dans `X-Real-IP`, jamais dans `X-Forwarded-For`, que le client peut falsifier |
| Mot de passe exposé | Hachés Argon2id dans le simulateur ; aucun mot de passe, jeton, cookie, e-mail ni `user_id` dans les journaux, vérifié par des tests qui capturent les journaux |
| Fuite de détails techniques | Erreurs au format commun `{ code, message }`, en français ; erreur interne → 500 générique, détail côté serveur seulement |
| Secrets | Aucun secret dans le dépôt (gitleaks en CI) ; secrets de production en variables scellées Railway |

### Usage de l'IA

Conformément au CDC §9 et à ADR-25, l'équipe a utilisé des assistants de code IA :

- **Grégory** : Claude (Anthropic) ;
- **Maxime** : Claude Code (Anthropic) ;
- **Simon** : Claude ;
- **Mael** : Claude Code (Anthropic).

- **À quoi** : générer du code et des tests à partir des exigences numérotées de `spec/`, relire des PR, rédiger une partie de la documentation.
- **Règles** :
  - tout ce qui est fusionné est relu par un autre membre, testé, et son auteur sait l'expliquer (constitution §11) ;
  - chaque test porte l'identifiant du critère qu'il vérifie ;
  - les décisions restent humaines et sont consignées dans [decisions.md](spec/decisions.md) ;
  - l'IA ne décide ni d'une exigence ni d'une fusion ;
  - aucun secret ni aucune donnée réelle ne lui est confié : le projet ne manipule que les données fictives de HAC-DATA-001.
- **Historique Git** : aucune ligne de co-auteur IA, conformément à ADR-26 (hook `commit-msg`). Chaque commit est attribué à l'auteur de la PR, qui sait expliquer son code ; un autre membre la relit avant fusion. L'usage de l'IA est déclaré ici, une fois pour tout le projet.

### Limites connues

- **Simulateur, pas service réel** : PULSE n'a jamais été branché sur le vrai service d'authentification. La compatibilité repose sur le contrat HAC-API-001. Les jetons sont gardés en mémoire : un redémarrage du simulateur déconnecte tout le monde.
- **Pas de révocation de jeton** : le contrat n'en prévoit pas. « Se déconnecter » efface le cookie, mais le jeton reste valide côté service jusqu'à son expiration (1 h).
- **Limite de connexion en mémoire** : elle vaut pour une seule instance de `pulse-api`, ce qui suffit en V1. Elle compte par IP : plusieurs salariés derrière une même IP d'entreprise partagent les 5 essais par minute. Vérifié en ligne le 16/12 : un `X-Real-IP` inventé par le client ne contourne pas la limite (ACC-AUTH-05).
- **Comptes de démo publics** : leurs mots de passe sont dans ce README. N'importe qui peut se connecter sur l'URL publique, y compris en admin. Risque accepté (données synthétiques), et la base est rechargée avant la démo.
- **Hébergement gratuit** : mise en veille de Railway (premier appel lent, parfois une 502 au réveil), crédit mensuel limité, un seul membre voit les journaux ([hosting.md](spec/hosting.md)). Pas de sauvegarde de base : restaurer revient à refaire le seed (ADR-32). Pas de supervision.
- **App desktop** : l'app Tauri (`make desktop`) ne se lance que depuis les sources et sur macOS ; aucun installateur n'est fourni. Elle ouvre le site dans une fenêtre, sans fonction de plus que le navigateur.
- **Tests de l'interface** : les parcours sont couverts par les E2E Playwright (REC-01 à REC-13). Il n'y a pas de tests unitaires des composants React.
- **Hors périmètre V1** : OAuth2 / OIDC / SSO, MFA, mot de passe oublié, création de compte, MongoDB, conteneurisation, pipeline de mise en production (voir L7 pour la suite).

## Liens

- Suivi : https://trello.com/b/Ed35xHmf/mspr
- Maquettes de référence : HAC-UX-001 (dossier projet) ; ce que l'on en reprend : ADR-39 dans [spec/decisions.md](spec/decisions.md)
