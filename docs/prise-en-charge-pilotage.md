# PULSE V1 – Note de prise en charge et dossier de pilotage

Livrables L1 et L2 (MSPR TPRE501), réunis en un seul document comme le sujet l'autorise (§7). Squad : Mael Bourdin (pilote), Grégory, Maxime, Simon. État au 14 décembre 2026 ; les détails sont dans [spec/](../spec/README.md), qui fait foi.

---

## Partie 1 – Note de prise en charge (L1)

### 1.1 Éléments reçus

| Document | Ce que nous en avons tiré |
|---|---|
| Sujet MSPR TPRE501 | Mission, livrables L1 à L8, hors périmètre (§6), critères de revue de version (§5.6) |
| HAC-PROD-001 Cadrage fonctionnel | Fonctionnalités F1 à F6, règles de gestion RG-*, objectifs OBJ-* |
| HAC-TECH-001 SI existant | PULSE est un composant **à côté** du socle Java / Spring, relié par contrats HTTP ; PostgreSQL ; pas de pipeline de mise en production |
| HAC-API-001 Contrat d'authentification | `POST /login`, `GET /me`, codes 400 / 401 / 403 / 503, que notre simulateur reproduit à l'identique |
| HAC-BACKLOG-001 Backlog initial | User stories US-*, reprises dans notre backlog avec estimations et dépendances |
| HAC-DATA-001 Données fictives | 4 comptes (dont un admin et un compte désactivé), défis, objectifs, participations : notre seed |
| HAC-UX-001 Parcours et écrans | 7 écrans de référence (p.4 à p.11), à suivre sans les reproduire « au pixel près » (p.2) |
| HAC-ACC-001 Critères d'acceptation | Critères ACC-* et scénarios de recette REC-01 à REC-13, qui pilotent nos tests |

### 1.2 Objectifs de réalisation

Livrer une V1 **exécutable de bout en bout**, démontrable en ligne et en local, et reprenable :
- **F1** connexion via le service d'authentification (simulé), session, rôles USER et FUNCTIONAL_ADMIN ;
- **F2** préférences, **F3** objectifs personnels, **F4** défis, **F5** progression, **F6** administration des défis ;
- sécurité et confidentialité : droits vérifiés côté API, identité venue uniquement du service d'auth, aucune donnée individuelle visible par l'admin ;
- les 13 scénarios REC passés en tests automatisés et en recette manuelle avec captures.

### 1.3 Ambiguïtés relevées

Le registre complet est dans [spec/ambiguites.md](../spec/ambiguites.md) (HAC-PROD-001 §11 demande de les signaler avant de trancher).

| # | Ambiguïté | Proposition retenue |
|---|---|---|
| AMB-01 | US-CHAL-02/03 citent ACC-CHAL-09 et RG-CHAL-09, introuvables | Renvois ignorés, signalés |
| AMB-02 | Samira : métrique `CHALLENGES_ACTIVE = 2`, mais 3 participations actives | Compter depuis les participations ; REC-10 joué avec Alex |
| AMB-03 | « Statut cohérent » avec les dates (RG-ADM-03) contre statut saisi par l'admin | Statut saisi (ADR-19), contrôle de cohérence à valider par le Produit |
| AMB-05 | Maquette p.8 : « Rejoindre » sur un défi déjà rejoint ; p.9 : « 7 800 pas aujourd'hui » | Suivre les données (`canJoin`, progression cumulée) |
| AMB-04, 06, 07, 08 | Quitter un défi, réactiver un objectif, progression d'un défi, espace personnel de l'admin | Tranchées : F4-R08, ADR-21, ADR-22, ADR-27 |
| AMB-09 | Effet de `participationDefis` dans les préférences | Affiché seulement en V1 |

### 1.4 Hypothèses

- Le simulateur suffit pour la V1 : brancher le vrai service ne change que `AUTH_SERVICE_URL` ([architecture.md](../spec/architecture.md) → Remplacer le simulateur).
- Les données sont **100 % synthétiques** : les mots de passe de démonstration publiés sont acceptables dans un environnement de recette (ACC-SEC-02), et restaurer revient à relancer le seed (ADR-32).
- Le statut d'un défi n'est jamais calculé depuis la date du jour : les données datent de février 2026 (ADR-19).
- Une base PostgreSQL propre à PULSE, schéma de travail V1, distincte de la base historique (ADR-13).

### 1.5 Risques identifiés

| Risque | Effet | Parade |
|---|---|---|
| Rust, nouveau pour l'équipe (ADR-01) | Retard sur F1 à F6 | 2 h de prise en main en S0, un seul style de code, revues croisées, IA comme assistant relu |
| Reprise en V2 par une équipe Java | Coût d'apprentissage | Contrat HTTP + OpenAPI : PULSE reste remplaçable ; écrit dans le bilan (L7) |
| Sécurité (risque principal cité par l'équipe) | Fuite de données, accès admin | Référent sécurité, cookie httpOnly, `/me` à chaque requête, contrôles de rôle par groupe de routes, gitleaks et `cargo deny` en CI |
| Dépendances entre fonctionnalités (F1 bloque les routes F2 à F6) | Intégration tardive | PR empilées sur la session dès qu'elle existe ; domaines testés sans session |
| Hébergement gratuit (Railway Free, Neon) | Limite de services, crédit épuisé | Démo locale en secours, vidéo de secours (#80) |
| Comptes de démo publics en ligne | Données modifiées avant la démo | `make seed-remote` juste avant la soutenance |

### 1.6 Périmètre retenu

**MUST** : F1 à F6, simulateur conforme à HAC-API-001, contrôles de droits, REC-01 à REC-13, accessibilité AA, CI bloquante et branches protégées.
**SHOULD** : contenus admin (F6-R08), mise en ligne Railway, E2E WebKit et mobile.
**COULD** : app desktop Tauri, environnement `staging`, releases automatiques.
**Hors périmètre** (sujet §6) : IAM, SSO, MFA, microservices, conteneurisation industrielle, pipeline CI/CD de mise en production, modèle d'IA.

Ordre de sacrifice si le temps manque, du premier au dernier : Tauri, E2E WebKit et mobile, AAA, contenus admin, types générés, releases automatiques, mise en ligne ([organisation.md](../spec/organisation.md) → Priorités).

---

## Partie 2 – Dossier de pilotage (L2)

### 2.1 Backlog opérationnel

Tableau Trello : https://trello.com/b/Ed35xHmf/mspr, régénéré à partir des specs (ADR-33). Il compte 9 epics et 52 tickets, plus 3 WON'T gardés pour tracer les arbitrages. Chaque carte porte une priorité MoSCoW, une estimation, ses dépendances et une issue GitHub (#21 à #84). Une carte = une exigence ou un groupe d'exigences de spec (`F3-R07 – Suspendre un objectif`).

Colonnes : Backlog → À faire → En cours (2 cartes au plus par personne) → En revue (PR hors brouillon, CI verte) → Terminé (PR fusionnée, définition de fini respectée).

### 2.2 Répartition des responsabilités

| Membre | Fonctionnalités | Rôle transverse |
|---|---|---|
| Mael | Socle (workspace, base, seed, squelettes API et React), F6 Administration | Pilote : planning, Trello, arbitrages ; hébergement ; administration du dépôt |
| Grégory | F1 Authentification (simulateur et session) | Référent sécurité |
| Maxime | F2 Préférences, F3 Objectifs | Référent recette, qualité et CI |
| Simon | F4 Défis, F5 Progression | Référent interface et accessibilité |

Chacun porte ses fonctionnalités de bout en bout (spec, domaine, API, écran, tests) et commite son propre code.

### 2.3 Planification des itérations

| Sprint | Contenu | Critère de fin | État au 14/12 |
|---|---|---|---|
| S0 Socle | Workspace, migrations, seed, squelettes, CI, `make dev` | `make dev` démarre chez les 4 | Fait : v0.1.0 le 04/12, socle livré dans la v0.2.0 |
| S1 Fonctionnalités | F1 à F6 en parallèle | Tests verts et démo de chaque fonctionnalité | Domaines fusionnés ; routes et écrans en revue, empilés sur la session F1 |
| S2 Recette | E2E REC-01 à 13, axe, corrections, contenus (SHOULD) | 13 REC verts en local, recette en ligne | Playwright en revue (#134 à #136) |
| S3 Livrables | L1 à L8, vidéo de secours, répétition | Répétition chronométrée faite | En cours : L1-L2, L3, L6, L7-L8 |

Versions : v0.1.0 (specs, CI), v0.2.0 (socle en production), v0.3.0 (F1 à F6), v1.0.0 (version de soutenance) ([release.md](../spec/release.md)).

### 2.4 Règles de fonctionnement de l'équipe

Détail dans [spec/workflow.md](../spec/workflow.md).
- **Spec d'abord** : un comportement absent de `spec/` se propose dans une PR de spec avant d'être codé.
- **Git** : `main` = version livrée, `develop` = intégration ; personne ne pousse dessus. Une carte = une branche = une PR de moins de 400 lignes.
- **Revue** : 1 approbation d'un autre membre, CI verte (`rust`, `web`, `secrets`, `pr-title`), conversations résolues ; toute PR qui touche la session, le client d'auth ou `/admin` est relue par le référent sécurité.
- **Commits** : convention Angular, en français ; un `feat` ou `fix` cite l'exigence (`[F6-R03]`). Aucune ligne de co-auteur IA (ADR-26).
- **Tests** : chaque test porte l'identifiant du critère qu'il vérifie ; `spec/traceability.md` relie exigences, critères et tests.
- **IA** : autorisée comme assistant (CDC §9) ; tout est relu, testé et expliqué par son auteur ; usage déclaré dans L5.

### 2.5 Journal des principaux arbitrages

Toutes les décisions sont dans [spec/decisions.md](../spec/decisions.md), chacune avec sa raison et les options écartées.

| Date | Décision | Raison |
|---|---|---|
| 24/11 | Réécriture en Rust (Axum, sqlx), React 19, Tauri 2 ; specs dans `spec/` qui font foi (ADR-01) | Langage compilé et léger ; PULSE reste à côté du socle Java, relié par HTTP |
| 24-25/11 | Session par cookie httpOnly, `/me` appelé à chaque requête, sans cache (ADR-10) | Jeton invisible pour JavaScript ; expiration et 503 démontrables en direct |
| 24-25/11 | L'admin ne voit rien des participants ; pas d'espace personnel pour l'admin (ADR-23, ADR-27) | Confidentialité (RG-ADM-06, RG-AUTH-05) |
| 27/11 | `main` / `develop`, squash vers `develop`, CI bloquante et rulesets sans exception (ADR-28, ADR-29) | Stratégie simple (CDC §5.2), version démontrable toujours stable |
| 27/11 | Railway déploie `main` après la CI verte ; base sur Neon (ADR-30, ADR-35) | Pas de pipeline de mise en production à écrire (sujet §6) ; base accessible à toute l'équipe |
| 04/12 | Report de `main` dans `develop` après chaque promotion | Le ruleset de `main` exige une branche à jour |
| 04/12 | Livrer le socle en v0.2.0, F1 à F6 en v0.3.0 | Mettre la production en ligne tôt et itérer dessus |
| 14/12 | Maquettes : structure, textes et couleurs de statut repris ; libellés en français et contrastes 7:1 (ADR-39) | La maquette n'a pas à être reproduite au pixel près ; l'accessibilité passe avant la teinte exacte |
