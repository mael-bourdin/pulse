# Recette PULSE V1 (livrable L6)

> Document en préparation : les résultats, dates et captures se remplissent pendant la recette, sur une version fusionnée. Une case vide veut dire « pas encore exécuté ».

## 1. Méthode

| | |
|---|---|
| Version testée | commit renvoyé par `/health` : à compléter |
| Environnement | en ligne sur `staging` ; en local pour les tests automatisés |
| Données | HAC-DATA-001 rechargées avant chaque campagne, puis de nouveau avant REC-10, car REC-07 et REC-08 changent les compteurs d'Alex ; comptes fictifs du [README](../README.md) |
| Testeurs | à compléter ; chaque scénario est joué par quelqu'un d'autre que l'auteur de la fonctionnalité |

La recette se fait en deux temps. `make e2e` joue les scénarios dans un navigateur, sur Chromium, WebKit et WebKit mobile en 390 px. Chaque scénario est ensuite rejoué à la main sur `staging`, avec une capture. Règles complètes : [spec/testing.md](../spec/testing.md).

Résultats possibles : **OK**, **KO** (avec l'anomalie liée) ou **Partiel** (l'écart est expliqué en partie 5).

## 2. Scénarios (HAC-ACC-001 §11)

| Scénario | Étapes | Résultat attendu | Résultat | Date | Capture | Anomalie |
|---|---|---|---|---|---|---|
| REC-01 connexion | Se connecter en tant qu'Alex | Arrivée sur « Mon espace », nom d'Alex affiché | | | | |
| REC-02 mauvais identifiants | Mauvais mot de passe avec l'adresse d'Alex, puis avec une adresse inconnue | Même message dans les deux cas, rien n'indique si le compte existe | | | | |
| REC-03 compte désactivé | Se connecter en tant que Thomas Roy | Connexion refusée, message sur le compte désactivé | | | | |
| REC-04 service indisponible | Ouvrir une session, puis rendre le simulateur indisponible (503) avec `make auth-down-remote ENV=staging`. Recharger la page, puis tenter une connexion depuis une fenêtre privée. Rétablir ensuite le simulateur avec `make auth-up-remote ENV=staging` et vérifier qu'une connexion passe avant REC-05 | Message d'indisponibilité, session conservée, l'application ne plante pas | | | | |
| REC-05 vérification de session | Se connecter, recharger la page, lire le journal de `pulse-api` | Identité d'Alex retrouvée ; ligne `GET /api/v1/auth/me` en 200, sans jeton | | | | |
| REC-06 préférences | Alex ouvre ses préférences, change le thème et la fréquence, recharge | Valeurs de pref-001 au départ, nouvelles valeurs après rechargement | | | | |
| REC-07 objectif | Alex crée un objectif, met à jour sa progression, le suspend, le réactive, le clôture | L'objectif est dans la liste, chaque état est affiché, un objectif clôturé n'est plus modifiable | | | | |
| REC-08 défi ouvert | Alex rejoint chl-005 | Participation active visible dans son espace | | | | |
| REC-09 défi fermé | Alex tente de rejoindre chl-004 | Refus, avec la raison | | | | |
| REC-10 synthèse | Alex ouvre sa progression | Valeurs conformes à HAC-DATA-001 | | | | |
| REC-11 accès admin | Se connecter en tant que Léa | Accès à l'administration | | | | |
| REC-12 admin refusé | Alex ouvre `/admin` et appelle `/api/v1/admin/challenges` | Écran d'accès refusé, réponse 403 de l'API | | | | |
| REC-13 défi créé ou modifié | Léa crée un défi, puis le modifie ; Alex ouvre la liste après chaque étape | Le défi, puis sa modification, sont enregistrés et visibles par Léa et par Alex | | | | |

## 3. Critères d'acceptation

Le détail, critère par critère, est dans [spec/traceability.md](../spec/traceability.md). Bilan à compléter à la fin de la recette.

| Domaine | Vérifiés | Écarts |
|---|---|---|
| Général (ACC-GEN) | | |
| F1 authentification (ACC-AUTH) | | |
| F2 préférences (ACC-PREF) | | |
| F3 objectifs (ACC-GOAL) | | |
| F4 défis (ACC-CHAL) | | |
| F5 progression (ACC-PROG) | | |
| F6 administration (ACC-ADM) | | |
| Sécurité et qualité (ACC-SEC, ACC-QUAL) | | |

### Conditions bloquantes (HAC-ACC-001 §12)

| # | Constat à exclure | Vérification | Exclu ? |
|---|---|---|---|
| 1 | L'application ne se lance pas depuis le dépôt | Clone neuf, en suivant le README | Oui. 16/12, `7c48850` : `make setup`, `make seed` et `make dev` depuis un clone neuf (macOS), connexion d'Alex et de Léa réussie |
| 2 | Écrans sans logique | REC-06 à REC-10, rechargement compris | |
| 3 | Simulateur absent ou hors contrat | Tests de contrat du simulateur, REC-01 à REC-05 | |
| 4 | Un USER accède à l'administration | REC-12 | |
| 5 | PULSE lit les données du simulateur sans passer par l'API | `make lint` contrôle la dépendance entre les crates ; `grep -rn -e 'auth[-_]simulator' -e 'users.json' crates/pulse-api crates/pulse-domain` ne montre aucune lecture des données du simulateur | Oui. 16/12, `7c48850` : `make lint` passe, le `grep` ne renvoie rien |
| 6 | Mot de passe ou donnée sensible exposé | Après REC-01 à REC-13 : réponses de l'API (onglet Réseau), écrans et journaux de `staging` relus. Aucun mot de passe, aucune donnée individuelle d'un autre salarié, y compris côté admin ; le jeton n'apparaît que dans le cookie httpOnly. Rejouer A1 : changer d'utilisateur dans le même onglet après une session expirée, les préférences du premier ne sont ni affichées ni enregistrées pour le second | |
| 7 | Fonctionnalité non démontrable | REC-01 à REC-13 | |
| 8 | Défis non administrables | REC-13 | |
| 9 | Une erreur d'authentification casse l'application | REC-04 | |
| 10 | Données réelles | Comptes et jeu de données fictifs uniquement | Oui. Seul HAC-DATA-001 est chargé (`make seed`) |

## 4. Anomalies et corrections

| # | Anomalie | Gravité | Correction | État |
|---|---|---|---|---|
| A1 | Session expirée puis connexion d'un autre utilisateur dans le même onglet : les préférences du premier restaient affichées et pouvaient être enregistrées sur le compte du second | Critique (§12, condition 6) | Cache vidé au changement de session (#131), test dans `e2e/rec-06` | Corrigée (#154) |
| A2 | Le mot de passe envoyé pouvait être recopié dans un journal `trace` ou une réponse 422 du simulateur | Critique (§12, condition 6) | Rejets d'Axum coupés du journal, 400 du contrat à la place du 422 (#101) | Corrigée (#154) |
| A3 | Identifiants tronqués au-delà de 999 : le millième objectif recevait `goal-100`, déjà pris | Non bloquante | Corrigé partout (#121, #126, #130, #132), avec un test au-delà de 999 pour chaque type d'identifiant | Corrigée (#154) |
| A4 | Trois vulnérabilités publiées dans `serde_json` 1.0.154 | Non bloquante | Passage en 1.0.157 (#128) | Corrigée |
| A5 | Page blanche juste après la connexion d'Alex, une fois #117 et #123 réunies : le tableau de bord remplace la session en cache par une donnée d'une autre forme | Critique (bloque REC-01) | Lire la session avec `useSession` dans `Dashboard.tsx` (#123), vérifié en local | Corrigée (#154) |
| A6 | Modification d'un défi impossible : l'écran envoie `challengeId` dans le corps, l'API le refuse (400) et aucun message ne s'affiche | Critique (§12, condition 8, bloque REC-13) | `challengeId` retiré du corps et erreur affichée (#142), test dans `e2e/rec-11-13-admin` | Corrigée (#154) |
| A7 | À 320 px, le bouton « Se déconnecter » sort de l'en-tête de 13 px sur `/admin` | Non bloquante | `flex-wrap: wrap` sur `.user-menu` (#117), vérifié en local, test dans `e2e/a11y` | Corrigée (#154) |
| A8 | Sur Safari, « Annuler » dans un formulaire de `/admin` ou `/admin/contenus` ne rend pas le focus au bouton d'ouverture | Non bloquante | Garder le bouton cliqué (`event.currentTarget`) au lieu de `document.activeElement` (#142, #149), vérifié en local, test dans `e2e/rec-11-13-admin` | Corrigée (#154) |
| A9 | Les styles `.card`, `.badge` et `.alert` de l'écran des défis écrasent ceux de la connexion : les alertes perdent leur fond coloré | Non bloquante | Garder une seule définition, celle de #117 (#115) ; contrôle du fond dans `e2e/rec-01-05-connexion` | Corrigée (#154) |

## 5. Écarts restants

- Critères AAA non visés : 1.2.x, il n'y a pas de vidéo ; 3.1.3 et 3.1.4, il n'y a pas de jargon à définir ([spec/accessibility.md](../spec/accessibility.md)).
- La déconnexion efface le cookie mais ne révoque pas le jeton, qui expire seul : le contrat HAC-API-001 ne prévoit pas de révocation.
- Limite de connexion (ACC-AUTH-05) : vérifiée en ligne le 16/12, le sixième essai reçoit 429 même avec un `X-Real-IP` et un `X-Forwarded-For` inventés et changés à chaque fois. Elle compte par adresse IP exacte : si le site devient joignable en IPv6, il faudra compter par préfixe /64. Aujourd'hui, son domaine n'a pas d'adresse IPv6.
- À compléter après la recette.
