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
| `make seed-remote` | Recharge les données de la base en ligne, après confirmation (`.env.production`, jamais versionné) |
| `make auth-down-remote` / `make auth-up-remote` | Le 503 sur la version en ligne, via `railway ssh` (CLI Railway connectée au projet) |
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

## Liens

- Suivi : https://trello.com/b/Ed35xHmf/mspr
- Maquettes de référence : HAC-UX-001 (dossier projet) ; ce que l'on en reprend : ADR-39 dans [spec/decisions.md](spec/decisions.md)
