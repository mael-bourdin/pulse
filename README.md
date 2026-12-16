# PULSE V1 – Coach & Challenges

Premier incrément du programme PULSE de HealthAI Coach (MSPR TPRE501, bloc 1 CDA). Les utilisateurs gèrent leurs préférences, leurs objectifs, leurs défis et suivent leur progression ; les administrateurs fonctionnels gèrent les défis. Application web responsive, avec une app desktop Tauri en option.

## État

La V1 est en cours de réécriture en Rust. Les spécifications dans [spec/](spec/) font foi : commencer par [spec/README.md](spec/README.md). La première version en TypeScript reste dans l'historique Git.

## Stack

- API PULSE : Rust, Axum 0.8, sqlx 0.8, PostgreSQL 16
- Simulateur d'authentification (contrat HAC-API-001) : Rust, Axum 0.8
- Front : React 19, Vite, TypeScript
- Desktop : Tauri 2

Composants, flux, organisation du dépôt et configuration : [spec/architecture.md](spec/architecture.md).

## Hook Git

Le hook `.githooks/commit-msg` retire les lignes de co-auteur IA des messages de commit. À activer une fois après le clonage :

```bash
git config core.hooksPath .githooks
```

## Comptes de démonstration (HAC-DATA-001, données fictives)

| Compte | Mot de passe | Rôle / état | Scénario |
|---|---|---|---|
| alex.martin@demo.healthaicoach.fr | `DemoPassword!` | USER, ACTIVE | REC-01, 05–10, 12 |
| samira.benali@demo.healthaicoach.fr | `DemoPassword!` | USER, ACTIVE | – |
| thomas.roy@demo.healthaicoach.fr | `DemoPassword!` | USER, **DISABLED** | REC-03 (403) |
| lea.bernard@demo.healthaicoach.fr | `AdminDemo!` | FUNCTIONAL_ADMIN | REC-11, 13 |

Ce sont des identifiants de démonstration fournis par le dossier projet. Le simulateur ne les stocke qu'**hachés (Argon2id)** dans `crates/auth-simulator/data/users.json` et ne les renvoie jamais.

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
- **Mael**, **Maxime**, **Simon** : **À COMPLÉTER**.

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
- **Limite de connexion en mémoire** : elle vaut pour une seule instance de `pulse-api`, ce qui suffit en V1. Elle compte par IP : plusieurs salariés derrière une même IP d'entreprise partagent les 5 essais par minute. À vérifier en ligne : que le proxy de Railway remplace bien un `X-Real-IP` envoyé par le client (ACC-AUTH-05).
- **Comptes de démo publics** : leurs mots de passe sont dans ce README. N'importe qui peut se connecter sur l'URL publique, y compris en admin. Risque accepté (données synthétiques), et la base est rechargée avant la démo.
- **Hébergement gratuit** : mise en veille de Railway (premier appel lent, parfois une 502 au réveil), crédit mensuel limité, un seul membre voit les journaux ([hosting.md](spec/hosting.md)). Pas de sauvegarde de base : restaurer revient à refaire le seed (ADR-32). Pas de supervision.
- **App desktop** : l'app Tauri est prévue (COULD, #44) mais n'est pas livrée en V1. PULSE s'utilise dans le navigateur, sur ordinateur comme sur mobile.
- **Tests de l'interface** : les parcours sont couverts par les E2E Playwright (REC-01 à REC-13). Il n'y a pas de tests unitaires des composants React.
- **Hors périmètre V1** : OAuth2 / OIDC / SSO, MFA, mot de passe oublié, création de compte, MongoDB, conteneurisation, pipeline de mise en production (voir L7 pour la suite).

## Liens

- Suivi : https://trello.com/b/Ed35xHmf/mspr
- Maquettes : https://www.figma.com/design/56cn1gPfEJSQqI6xDowlo1/MSPR
