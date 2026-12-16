# Recette PULSE V1 (livrable L6)

> Une case vide veut dire « pas encore exécuté ».

## 1. Méthode

| | |
|---|---|
| Version testée | `23dd546`, renvoyé par `/health` |
| Environnement | en ligne sur `staging` ; en local pour les tests automatisés |
| Données | HAC-DATA-001 rechargées avant chaque campagne, puis de nouveau avant REC-10, car REC-07 et REC-08 changent les compteurs d'Alex ; comptes fictifs du [README](../README.md) |
| Testeurs | passage du 16/12 joué avec Claude Code, à la demande de Maxime, dans un Chromium piloté par Playwright ; contrôle à la main : à compléter, par quelqu'un d'autre que l'auteur de la fonctionnalité |

La recette se fait en deux temps. `make e2e` joue les scénarios dans un navigateur, sur Chromium, WebKit et WebKit mobile en 390 px. Chaque scénario est ensuite rejoué sur `staging`, avec une capture. Règles complètes : [spec/testing.md](../spec/testing.md).

Résultats possibles : **OK**, **KO** (avec l'anomalie liée) ou **Partiel** (l'écart est expliqué en partie 5).

## 2. Scénarios (HAC-ACC-001 §11)

| Scénario | Étapes | Résultat attendu | Résultat | Date | Capture | Anomalie |
|---|---|---|---|---|---|---|
| REC-01 connexion | Se connecter en tant qu'Alex | Arrivée sur « Mon espace », nom d'Alex affiché | OK | 16/12 | [écran](captures/rec-01.png) | – |
| REC-02 mauvais identifiants | Mauvais mot de passe avec l'adresse d'Alex, puis avec une adresse inconnue | Même message dans les deux cas, rien n'indique si le compte existe | OK | 16/12 | [compte existant](captures/rec-02-compte-existant.png), [compte inconnu](captures/rec-02-compte-inconnu.png) | – |
| REC-03 compte désactivé | Se connecter en tant que Thomas Roy | Connexion refusée, message sur le compte désactivé | OK | 16/12 | [écran](captures/rec-03.png) | – |
| REC-04 service indisponible | Ouvrir une session, puis rendre le simulateur indisponible (503) avec `make auth-down-remote ENV=staging`. Recharger la page, puis tenter une connexion depuis une fenêtre privée. Rétablir ensuite le simulateur avec `make auth-up-remote ENV=staging` et vérifier qu'une connexion passe avant REC-05 | Message d'indisponibilité, session conservée, l'application ne plante pas | OK | 16/12 | [session ouverte](captures/rec-04-session-ouverte.png), [fenêtre privée](captures/rec-04-fenetre-privee.png), [session conservée](captures/rec-04-session-conservee.png) | – |
| REC-05 vérification de session | Se connecter, recharger la page, lire le journal de `pulse-api` | Identité d'Alex retrouvée ; ligne `GET /api/v1/auth/me` en 200, sans jeton | OK | 16/12 | [écran](captures/rec-05.png) | – |
| REC-06 préférences | Alex ouvre ses préférences, change le thème et la fréquence, recharge | Valeurs de pref-001 au départ, nouvelles valeurs après rechargement | OK | 16/12 | [avant](captures/rec-06-avant.png), [après rechargement](captures/rec-06-apres-rechargement.png) | – |
| REC-07 objectif | Alex crée un objectif, met à jour sa progression, le suspend, le réactive, le clôture | L'objectif est dans la liste, chaque état est affiché, un objectif clôturé n'est plus modifiable | OK | 16/12 | [créé et mis à jour](captures/rec-07-cree-et-mis-a-jour.png), [suspendu](captures/rec-07-suspendu.png), [clôturé](captures/rec-07-cloture.png) | – |
| REC-08 défi ouvert | Alex rejoint chl-005 | Participation active visible dans son espace | OK | 16/12 | [défi rejoint](captures/rec-08-rejoint.png), [progression](captures/rec-08-espace.png) | – |
| REC-09 défi fermé | Alex tente de rejoindre chl-004 | Refus, avec la raison | OK | 16/12 | [écran](captures/rec-09.png) | – |
| REC-10 synthèse | Alex ouvre sa progression | Valeurs conformes à HAC-DATA-001 | OK | 16/12 | [écran](captures/rec-10.png) | – |
| REC-11 accès admin | Se connecter en tant que Léa | Accès à l'administration | OK | 16/12 | [écran](captures/rec-11.png) | – |
| REC-12 admin refusé | Alex ouvre `/admin` et appelle `/api/v1/admin/challenges` | Écran d'accès refusé, réponse 403 de l'API | OK | 16/12 | [écran](captures/rec-12.png) | – |
| REC-13 défi créé ou modifié | Léa crée un défi, puis le modifie ; Alex ouvre la liste après chaque étape | Le défi, puis sa modification, sont enregistrés et visibles par Léa et par Alex | OK | 16/12 | [créé, Léa](captures/rec-13-lea-cree.png), [créé, Alex](captures/rec-13-alex-apres-creation.png), [modifié, Léa](captures/rec-13-lea-modifie.png), [modifié, Alex](captures/rec-13-alex-apres-modification.png) | – |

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
| 2 | Écrans sans logique | REC-06 à REC-10, rechargement compris | Oui. REC-06 à REC-10 OK en ligne, valeurs relues après rechargement |
| 3 | Simulateur absent ou hors contrat | Tests de contrat du simulateur, REC-01 à REC-05 | Oui. Tests de contrat verts en CI, REC-01 à REC-05 OK en ligne |
| 4 | Un USER accède à l'administration | REC-12 | Oui. REC-12 : écran « Droits insuffisants » et 403 de l'API |
| 5 | PULSE lit les données du simulateur sans passer par l'API | `make lint` contrôle la dépendance entre les crates ; `grep -rn -e 'auth[-_]simulator' -e 'users.json' crates/pulse-api crates/pulse-domain` ne montre aucune lecture des données du simulateur | Oui. 16/12, `7c48850` : `make lint` passe, le `grep` ne renvoie rien |
| 6 | Mot de passe ou donnée sensible exposé | Après REC-01 à REC-13 : réponses de l'API (onglet Réseau), écrans et journaux de `staging` relus. Aucun mot de passe, aucune donnée individuelle d'un autre salarié, y compris côté admin ; le jeton n'apparaît que dans le cookie httpOnly. Rejouer A1 : changer d'utilisateur dans le même onglet après une session expirée, les préférences du premier ne sont ni affichées ni enregistrées pour le second | Oui. 16/12, `23dd546` : aucun mot de passe ni jeton dans les réponses de l'API vues par le navigateur, ni dans les journaux des deux services pendant la campagne. A1 rejouée : Samira voit ses propres préférences, inchangées en base ([capture](captures/a1-samira.png)) |
| 7 | Fonctionnalité non démontrable | REC-01 à REC-13 | Oui. REC-01 à REC-13 OK en ligne |
| 8 | Défis non administrables | REC-13 | Oui. REC-13 : création et modification visibles par Léa et par Alex |
| 9 | Une erreur d'authentification casse l'application | REC-04 | Oui. REC-04 : message affiché, session conservée, connexion possible après le rétablissement |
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
- Aucun défilement horizontal en ligne le 16/12, sur les 8 écrans, à 390 px et à 640 px (la largeur utile d'un écran de 1280 px zoomé à 200 %).
- VoiceOver, zoom à 200 % et smartphone réel : pas encore vérifiés à la main.
