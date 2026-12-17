---
marp: true
paginate: true
lang: fr
title: PULSE V1 – Bilan et recommandations
---

<!--
Livrables L7 (bilan, recommandations V2) et L8 (support de soutenance), 20 min.
Déroulé : spec/organisation.md → Soutenance. Une diapositive par « --- ».
Les résultats viennent de la recette du 16/12 (`docs/recette.md`).
Avant la soutenance : aucune ne doit rester.
-->

# PULSE V1 – Coach & Challenges

HealthAI Coach · bilan de la V1 et recommandations

Mael · Grégory · Maxime · Simon

---

## Contexte et objectifs

<!-- Mael · 2 min -->

- Un premier incrément **à côté** du SI existant (socle Java / Spring), sans le modifier
- Un salarié gère ses préférences, ses objectifs, ses défis et suit sa progression
- Un administrateur fonctionnel gère les défis, sans voir les données individuelles
- L'authentification suit le contrat HAC-API-001, joué par un simulateur
- Données fictives uniquement (HAC-DATA-001)

---

## Démarche : la spécification fait foi

<!-- Mael · 2 min, avec la diapositive suivante -->

- Exigences numérotées `Fx-Ryy`, critères ACC et scénarios REC tracés (`traceability.md`)
- Décisions consignées avec l'alternative écartée (`decisions.md`)
- Ambiguïtés du dossier signalées plutôt que tranchées en silence (`ambiguites.md`)
- Usage de l'IA comme assistant, déclaré ; chacun explique le code qu'il fusionne

---

## Organisation

- Une personne porte sa fonctionnalité de bout en bout : spec, domaine, API, écran, tests

| Membre | Fonctionnalités | Rôle transverse |
|---|---|---|
| Mael | Socle, F6 Administration | Pilotage, hébergement |
| Grégory | F1 Authentification | Sécurité |
| Maxime | F2 Préférences, F3 Objectifs | Recette, qualité, CI |
| Simon | F4 Défis, F5 Progression | Interface, accessibilité |

- Une carte = une branche = une PR relue, avec une CI bloquante

---

## Démonstration

<!-- Chacun sur sa fonctionnalité · 7 min -->

| Étape | Compte | Qui |
|---|---|---|
| Connexion, identifiants refusés (401), service indisponible (503) | Alex | Grégory |
| Préférences et objectifs | Alex | Maxime |
| Rejoindre un défi, refus d'un défi terminé, progression | Alex | Simon |
| Accès admin refusé à un salarié, puis administration d'un défi | Alex, Léa | Mael |
| Smartphone, application desktop (bonus) | – | Non présentés : non vérifiés à la main |

**Secours si la démo échoue :** vidéo d'une minute du même parcours, enregistrée en local le 17/12, gardée hors du dépôt (Maxime)

---

## Architecture

<!-- Grégory · 3 min, avec les deux diapositives suivantes -->

```
Navigateur / app Tauri ──HTTPS, cookie──▶ pulse-api (Axum) ──▶ PostgreSQL 16
                                              │       └─ pulse-domain (règles pures)
                                              └──HTTP, HAC-API-001──▶ auth-simulator
```

- Monolithe modulaire ; simulateur séparé, comme l'impose le cahier des charges
- Même origine pour le site et l'API
- `pulse-domain` sans base ni HTTP : les règles métier se testent seules

---

## Sécurité et confidentialité

- Jeton dans un cookie `httpOnly`, `SameSite=Strict` ; identité revérifiée à chaque requête
- Droits vérifiés par l'API ; l'administrateur n'a aucun accès aux données individuelles
- Ressource d'un autre utilisateur : 404 ; rôle insuffisant : 403
- Limite de 5 connexions par minute et par IP ; mots de passe hachés en Argon2id
- Aucun secret dans le dépôt, contrôlé en CI

---

## Brancher le vrai service d'authentification

| Change | Ne change pas |
|---|---|
| L'URL `AUTH_SERVICE_URL` | Les règles métier et les routes |
| Le simulateur n'est plus déployé | Le client d'authentification, seul point de contact |
| La démonstration du 503 se fait autrement | Les tests de contrat, qui restent la référence |

Point ouvert : rôles ou statuts inconnus renvoyés par le service réel.

---

## Recette

<!-- Maxime · 2 min -->

| Indicateur | Résultat |
|---|---|
| Scénarios REC-01 à REC-13 réussis | 13 / 13, en ligne le 16/12 |
| Anomalies critiques ouvertes | 0 (4 trouvées, 4 corrigées) |
| Anomalies connues, non bloquantes | 0 ouverte (5 trouvées, 5 corrigées) |
| Accessibilité AA (axe, clavier, VoiceOver, zoom 200 %) | axe et clavier : OK (E2E) ; VoiceOver et zoom : non vérifiés à la main |
| Écran de 390 px sans défilement horizontal | OK sur les 8 écrans |

Détail : `docs/recette.md` (L6).

---

## Bilan : périmètre livré

<!-- Simon · 2 min jusqu'à la fin -->

| Fonctionnalité | État | Écart avec la spec |
|---|---|---|
| F1 Authentification | Livré | Déconnexion : cookie effacé, le jeton expire seul (contrat sans révocation) |
| F2 Préférences | Livré | « Participation aux défis » enregistrée, sans effet en V1 |
| F3 Objectifs | Livré | – |
| F4 Défis | Livré | Progression d'un défi en lecture seule, comme prévu |
| F5 Progression | Livré | – |
| F6 Administration | Livré | – |
| Contenus (SHOULD), desktop, AAA (bonus) | Livrés, AAA en partie | Desktop : macOS seulement. AAA : contraste 7:1 et cibles de 44 px |

---

## Difficultés rencontrées

| Difficulté | Effet | Réponse de l'équipe |
|---|---|---|
| Rust nouveau pour l'équipe | Compilation lente, installation longue sous Windows ; en échange, le compilateur refuse les cas oubliés | Règles métier isolées et testées sans base ; `fmt` et `clippy` bloquants en CI |
| Dépendances entre tickets (socle, session) | Toutes les routes attendaient la session ; aucune PR fusionnée du 5 au 12 décembre | PR empilées, puis réunies dans une seule branche (#154) |
| Défauts visibles seulement à l'assemblage | Page blanche après la connexion (A5), alors que chaque PR passait seule | E2E REC-01 à REC-13 sur la branche réunie |

---

## Limites connues de la V1

- La préférence « participation aux défis » est enregistrée, sans effet sur les défis
- La progression d'un défi est en lecture seule
- Aucune notification ni aucun rappel réellement envoyé
- Aucune sauvegarde de base : les données fictives se rechargent
- Le schéma de base est un schéma de travail, pas la persistance cible
- Reprise : une équipe Java devrait apprendre Rust

---

## Recommandations V2

<!-- Propositions à valider en équipe -->

1. **Données** : concevoir la persistance cible, étudier le besoin d'une base NoSQL
2. **Authentification** : brancher le service réel et fixer le traitement des rôles inconnus
3. **Produit** : trancher les ambiguïtés restées ouvertes, dont l'effet de la préférence « défis »
4. **Fonctionnel** : envoyer les rappels choisis dans les préférences
5. **Reprise** : décider qui maintient PULSE, avec le contrat HTTP comme frontière

---

## Recommandations V3

<!-- Propositions à valider en équipe -->

| Sujet | Pourquoi pas en V1 |
|---|---|
| Conteneurisation | Hors périmètre ; orientation de la trajectoire |
| Pipeline CI/CD complet de mise en production | Exclu par le cahier des charges ; la CI reste légère |

---

## Conclusion

- La V1 montre un parcours salarié et un parcours administrateur complets, **sans modifier** le SI existant : seul un contrat HTTP les relie
- Première décision attendue : qui maintient PULSE, et donc Rust ou Java pour la V2

**Questions ?**

---

## Annexe : questions probables du jury

| Question | Éléments de réponse |
|---|---|
| Pourquoi Rust face à un socle Java ? | Léger, compilé, cross-platform, envie de l'apprendre. PULSE est à côté du socle, relié par HTTP. Le risque de reprise est assumé |
| Pourquoi un simulateur ? | La squad n'a pas accès au service réel ; le contrat HAC-API-001 est respecté |
| Pourquoi pas de microservices ? | Hors périmètre ; un monolithe modulaire se démontre plus simplement |
| Pourquoi un cookie plutôt que `sessionStorage` ? | Le jeton reste invisible pour JavaScript |
| Que se passe-t-il si l'authentification tombe ? | Message d'indisponibilité (503), distinct d'un refus d'identifiants |
| Comment l'IA a-t-elle été utilisée ? | Assistant à partir des specs ; tout est relu, testé et expliqué par son auteur |
