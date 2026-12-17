# Changelog

## [1.0.0](https://github.com/mael-bourdin/pulse/compare/v0.1.0...v1.0.0) (2026-12-17)


### Fonctionnalités

* **api:** client du service d'auth [F1-R20, F1-R22, F1-R23] ([#111](https://github.com/mael-bourdin/pulse/issues/111)) ([d7ba406](https://github.com/mael-bourdin/pulse/commit/d7ba406a2292232fe7e658beba787f2a8d08a262))
* **api:** date du jour en europe/paris, injectable dans l'état [TECH-07] ([#93](https://github.com/mael-bourdin/pulse/issues/93)) ([9c86dc6](https://github.com/mael-bourdin/pulse/commit/9c86dc64ba91e4e667914940b9020f39f642bf65))
* **api:** squelette pulse-api, erreurs au format commun, /health et en-têtes [TECH-05] ([#89](https://github.com/mael-bourdin/pulse/issues/89)) ([7466162](https://github.com/mael-bourdin/pulse/commit/74661620325e5aa50f8b2c616e31ce00947d89d2))
* **challenges:** lire, rejoindre et quitter les défis en base [F4-R01, F4-R04, F4-R06, F4-R09] ([#126](https://github.com/mael-bourdin/pulse/issues/126)) ([5963649](https://github.com/mael-bourdin/pulse/commit/59636497132f08c1d4f63a3cf4d1a4b8667a5749))
* **db:** schéma initial et commande pulse-api migrate [TECH-03] ([#87](https://github.com/mael-bourdin/pulse/issues/87)) ([d7451fa](https://github.com/mael-bourdin/pulse/commit/d7451fa787658d98238de546d72d18d5b08849a5))
* **db:** seed hac-data-001 avec pulse-api seed --reset [TECH-04] ([#90](https://github.com/mael-bourdin/pulse/issues/90)) ([4f14383](https://github.com/mael-bourdin/pulse/commit/4f143832941ae8400c7d066d6ade9f59ca37ae20))
* **goals:** règles du domaine objectifs [F3-R02, F3-R04, F3-R05, F3-R06, F3-R07, F3-R09, F3-R10, F3-R11] ([#95](https://github.com/mael-bourdin/pulse/issues/95)) ([dfc22c9](https://github.com/mael-bourdin/pulse/commit/dfc22c9cde3f6e1a841a4963fd8c8e0ff47de0ba))
* **progress:** compter les objectifs par état [F5-R04] ([#107](https://github.com/mael-bourdin/pulse/issues/107)) ([4d74258](https://github.com/mael-bourdin/pulse/commit/4d742587b730e83da2db215889e28d39d574b610))
* réunir les pr ouvertes de F1 à F6, la recette et les livrables [F1-R01, F2-R01, F3-R01, F4-R01, F5-R01, F6-R01] ([#154](https://github.com/mael-bourdin/pulse/issues/154)) ([7c48850](https://github.com/mael-bourdin/pulse/commit/7c488509a7daf53f7c9634d21668575fdab5be0d))
* **web:** écran des défis avec rejoindre et quitter [F4-R01, F4-R03, F4-R09] ([#115](https://github.com/mael-bourdin/pulse/issues/115)) ([8c516c2](https://github.com/mael-bourdin/pulse/commit/8c516c21d70c382ad19f6a39a81249f726416bd7))
* **web:** squelette react, routes, mise en page et client api [TECH-06] ([#94](https://github.com/mael-bourdin/pulse/issues/94)) ([cef30fb](https://github.com/mael-bourdin/pulse/commit/cef30fb1aa0cfc125340047a7d3c093f436bd5dd))


### Corrections

* 503 et seed en ligne qui marchent sur staging [REC-04] ([#159](https://github.com/mael-bourdin/pulse/issues/159)) ([d8b6217](https://github.com/mael-bourdin/pulse/commit/d8b62173756a35715c94b140a179d40777121063))
* **web:** contrastes 7:1, cibles de 44 px, un seul bouton [F4-R01] ([#155](https://github.com/mael-bourdin/pulse/issues/155)) ([f76fc62](https://github.com/mael-bourdin/pulse/commit/f76fc62b45853cd36f7c78dc52597a179984adb5))


### Specs et documentation

* app desktop dans les limites et outils d'ia de l'équipe ([#157](https://github.com/mael-bourdin/pulse/issues/157)) ([799cddf](https://github.com/mael-bourdin/pulse/commit/799cddfc9e778f855ffbf6ac5bbac500f97a6e4a))
* autoriser les agents à déplacer les cartes trello de leur demandeur ([#104](https://github.com/mael-bourdin/pulse/issues/104)) ([5e8f59d](https://github.com/mael-bourdin/pulse/commit/5e8f59da2110345d7b65b4928bd25e08398a23df))
* compléter le bilan v1 et le support de soutenance ([#156](https://github.com/mael-bourdin/pulse/issues/156)) ([86c37fb](https://github.com/mael-bourdin/pulse/commit/86c37fb7963d74cf068b02ea84a515698c5fad5a))
* effet de rust dans le bilan v1 ([#160](https://github.com/mael-bourdin/pulse/issues/160)) ([23dd546](https://github.com/mael-bourdin/pulse/commit/23dd5465b0d6af7a31ff7abe7b5b4f924122f080))
* **recette:** résultats de la recette v1 ([#158](https://github.com/mael-bourdin/pulse/issues/158)) ([e39c56c](https://github.com/mael-bourdin/pulse/commit/e39c56c2e77859f47b3884dfd8304ddff610b5e9))
* **spec:** rec-01 à rec-13 passés en ligne dans la traçabilité ([#163](https://github.com/mael-bourdin/pulse/issues/163)) ([ffc6d7d](https://github.com/mael-bourdin/pulse/commit/ffc6d7dcfc0303c50dff8ba0a4a13cb23bf133d5))
* **spec:** report de main dans develop après chaque promotion ([#124](https://github.com/mael-bourdin/pulse/issues/124)) ([ddbc432](https://github.com/mael-bourdin/pulse/commit/ddbc432578ad2fe27364d5818bdf4b3c44e8dbeb))
* **spec:** v0.2.0 livre le socle, F1 à F6 passent en v0.3.0 ([#127](https://github.com/mael-bourdin/pulse/issues/127)) ([6096140](https://github.com/mael-bourdin/pulse/commit/609614071742d99ca57508c1e5a37c162cc72fc0))

## 0.1.0 (2026-12-04)


### Fonctionnalités

* **challenges:** ajouter les règles pour rejoindre et quitter un défi [F4-R03, F4-R08] ([0cd8f77](https://github.com/mael-bourdin/pulse/commit/0cd8f772a5d578022a5f7fe9416f3e02dc3eefb6))
* **challenges:** ajouter les règles pour rejoindre et quitter un défi [F4-R03, F4-R08] ([71e2bcb](https://github.com/mael-bourdin/pulse/commit/71e2bcbd4be7b247d536dd7aa94c933b61de7423))
* **challenges:** choisir la participation affichée [F4-R02] ([#99](https://github.com/mael-bourdin/pulse/issues/99)) ([b656d0a](https://github.com/mael-bourdin/pulse/commit/b656d0aaaccf3a0605c7cd6fb4d8dcf93c83fbf8))
* **progress:** choisir la période et compter les défis actifs [F5-R02, F5-R04] ([#105](https://github.com/mael-bourdin/pulse/issues/105)) ([018d1fb](https://github.com/mael-bourdin/pulse/commit/018d1fb79373ec2d479b2b6e4b5806c23f601911))
* **progress:** construire les 4 indicateurs de la synthèse [F5-R03] ([#100](https://github.com/mael-bourdin/pulse/issues/100)) ([cf3f486](https://github.com/mael-bourdin/pulse/commit/cf3f486fd795d368d60c606da774cf9e2b769d18))


### Specs et documentation

* ajouter agents.md et la copie des tickets trello ([#20](https://github.com/mael-bourdin/pulse/issues/20)) ([d985124](https://github.com/mael-bourdin/pulse/commit/d9851249635341abb8b5ac4aecfd062f6041936b))
* préparer la trame du bilan v1 et du support de soutenance ([#106](https://github.com/mael-bourdin/pulse/issues/106)) ([d134b30](https://github.com/mael-bourdin/pulse/commit/d134b30c229042182ecb0e949f7046d7125057ee))
* **spec:** compléter la traçabilité des exigences sans test ([#12](https://github.com/mael-bourdin/pulse/issues/12)) ([e98eeeb](https://github.com/mael-bourdin/pulse/commit/e98eeebfe53ed48190502cd2185ea32df9032c0c))
* **spec:** contrôler le rôle USER sur /me et répondre en json aux rejets techniques ([#7](https://github.com/mael-bourdin/pulse/issues/7)) ([5e3e1dc](https://github.com/mael-bourdin/pulse/commit/5e3e1dcf944d546da042a92e4235ef901cb199e8))
* **spec:** définir les champs des réponses et la synthèse de progression ([#10](https://github.com/mael-bourdin/pulse/issues/10)) ([658c2c6](https://github.com/mael-bourdin/pulse/commit/658c2c6d9f9e337e0fa8dfbe4afce194d5e99550))
* **spec:** distinguer l'absence de session d'une session expirée ([#9](https://github.com/mael-bourdin/pulse/issues/9)) ([2b17b3c](https://github.com/mael-bourdin/pulse/commit/2b17b3c98797fcae8349e7e2226b9ca7c0b895c9))
* **spec:** fixer le fuseau europe/paris pour la date du jour ([#6](https://github.com/mael-bourdin/pulse/issues/6)) ([3b7f4fc](https://github.com/mael-bourdin/pulse/commit/3b7f4fcbef8566ae603766b213981a56b023f8e4))
* **spec:** hébergement railway et neon, migrations et healthcheck ([#15](https://github.com/mael-bourdin/pulse/issues/15)) ([230abc6](https://github.com/mael-bourdin/pulse/commit/230abc6913aa6218d52cbeff34994b0b23c311b2))
* **spec:** lire l'ip client fournie par le proxy pour la limite de connexion ([#8](https://github.com/mael-bourdin/pulse/issues/8)) ([3bba902](https://github.com/mael-bourdin/pulse/commit/3bba90232f9e6e83301c5b8c75ceef45e52f60e2))
* **spec:** ordre de priorité des erreurs et content-type des écritures ([#11](https://github.com/mael-bourdin/pulse/issues/11)) ([6ec012a](https://github.com/mael-bourdin/pulse/commit/6ec012a48172694571e12f47a2807042bb5f947a))
* **spec:** préciser participationDefis et l'absence de préférences ([#5](https://github.com/mael-bourdin/pulse/issues/5)) ([b480d77](https://github.com/mael-bourdin/pulse/commit/b480d7776fdc7aa21be497a3d96acac0d99fbcde))
* **spec:** questions ouvertes sur le si existant, la reprise et le périmètre ([#3](https://github.com/mael-bourdin/pulse/issues/3)) ([1ad4fa7](https://github.com/mael-bourdin/pulse/commit/1ad4fa7294d25fe60f4aaf82a69808ebd8e291de))
* **spec:** questions ouvertes sur le workflow, la ci et l'hébergement ([#19](https://github.com/mael-bourdin/pulse/issues/19)) ([8a3d876](https://github.com/mael-bourdin/pulse/commit/8a3d87626304be0ebf99afd193462c704367ce89))
* **spec:** registre des ambiguïtés du dossier ([#17](https://github.com/mael-bourdin/pulse/issues/17)) ([2392525](https://github.com/mael-bourdin/pulse/commit/23925259d853d1a7a09c44ecfefb534ae2a19823))
* **spec:** règles de date de fin et d'unité des objectifs ([#4](https://github.com/mael-bourdin/pulse/issues/4)) ([b8ce373](https://github.com/mael-bourdin/pulse/commit/b8ce373d012f9d3fd14559c64e4b31fbcfb3de68))
* **spec:** tableau trello à 5 colonnes, priorités moscow et définitions de prêt et de fini ([#16](https://github.com/mael-bourdin/pulse/issues/16)) ([35be67f](https://github.com/mael-bourdin/pulse/commit/35be67f4fb49158434af4d7167e4f02072edb97a))
* **spec:** workflow git, commits angular et revues ([#14](https://github.com/mael-bourdin/pulse/issues/14)) ([18724a2](https://github.com/mael-bourdin/pulse/commit/18724a2665c2b54baeac0b24feaff40e0733e6b8))
