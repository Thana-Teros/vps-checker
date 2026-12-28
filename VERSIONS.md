# Versions

## 0.5.0 — version stable validée et publiée le 28 décembre 2026

- Commit du code stable validé : `bfa2edb97a674ddb783807dfdfa27d372ff67cc6` ; tag annoté `v0.5.0`, fusionné dans `main`.
- [Release GitHub 0.5.0](https://github.com/Thana-Teros/vps-checker/releases/tag/v0.5.0), publiée comme version stable.
- Image publique : `ghcr.io/thana-teros/vps-checker:0.5.0`, accessible sans authentification.
- Digest multiarchitecture : `sha256:29b673355ea4020d0121d28fdbaaf576ef3af564219a279bbd68fcf19c057bbe`.
- Digest du manifeste amd64 : `sha256:ca2aaefd015e2bd30b624d96436c0a61a5658a2aa19f9869aae8c36760927177`.
- Digest du manifeste arm64 : `sha256:ea796b9d6771561827aeb71b82dead43bb6a59c115a3eda47745e0f94adf989a`.
- [Validation CI stable](https://github.com/Thana-Teros/vps-checker/actions/runs/52326145737) : Rust, Docker amd64 et arm64 réussis ; 20 tests unitaires (1 test API ignoré par défaut), formatage, Clippy, compilation release, audit des 142 dépendances, API réelle en lecture seule, stabilité prolongée, reprise réseau, redémarrage et persistance des trois volumes, activation indépendante et contrôle des six nouvelles gammes présentes en France.
- [Publication GitHub/GHCR](https://github.com/Thana-Teros/vps-checker/actions/runs/52329876866) : images exactes validées, manifeste multiarchitecture, téléchargement anonyme et installation autonome avec Docker Compose réussis.
- Les digests des images 0.4.0 et eco-baremetal-test-65661e9 ont été revérifiés après publication et sont inchangés.

- Branche Eco/Bare Metal validée sur VM par l'utilisateur.
- So you Start, Rise, Advance, Game, Scale, High Grade, Infrastructure et autres offres dédiées activables indépendamment.
- Trois volumes de données et un bind mount commun ; modèles découverts dynamiquement et langues indépendantes par canal.
- Image de test publique `eco-baremetal-test-65661e9`, digest `sha256:5d2f60c9bc35c2113de47eddd134de38afc15b6ddb8a1c38cec56b89041920ec`. [CI de test](https://github.com/Thana-Teros/vps-checker/actions/runs/52305200338) et [publication de test](https://github.com/Thana-Teros/vps-checker/actions/runs/52308730458).
- Image 0.4.0 exacte archivée au format OCI, avec vérification SHA-256 de l'index, des deux manifestes, des configurations et de toutes les couches à partir du registre public. Archive locale `vps-checker-0.4.0-oci-verified.zip`, SHA-256 : `bb3abf1326f0353b3ce40e76ea48297509069fada9a245a8799effca8d05f64c`. Le tag 0.4.0 reste disponible.

## 0.4.0 — version stable validée et publiée le 28 décembre 2026

- Commit du code stable validé : `7ee7a5598c645926dc11abca43424f91ea2238ea` ; tag annoté `v0.4.0`.
- [Release GitHub 0.4.0](https://github.com/Thana-Teros/vps-checker/releases/tag/v0.4.0).
- Image publique : `ghcr.io/thana-teros/vps-checker:0.4.0`, accessible sans authentification.
- Digest multiarchitecture : `sha256:6f701a84f06322c7ed0e8f2ddfb0be2dfcace7d89d9b43111d3b233c51d71491`.
- Digest du manifeste amd64 : `sha256:d30cfaddd323cf506c4c9844890c1563e12c44ed695e6d819c485e9f66db15fb`.
- Digest du manifeste arm64 : `sha256:f94e616e4f5bffab5f3a944e971ac7206ed6be28f3d03e14be7c25f6a3b838c9`.
- Validation réussie des jobs Rust, Docker amd64 et Docker arm64 : [run 52283449094](https://github.com/Thana-Teros/vps-checker/actions/runs/52283449094) ; formatage, Clippy, compilation, audit des dépendances, 17 tests Rust réussis (1 contrôle API en direct ignoré par défaut), vérification OVHcloud en lecture seule, stabilité prolongée, reprise après coupure réseau, arrêt propre et quatre combinaisons d’activation VPS/Kimsufi.
- La CI a publié les artefacts exacts validés, vérifié le manifeste amd64/arm64 et réussi un pull anonyme de l’image 0.4.0.
- Les catalogues VPS et Kimsufi sont indépendants. Leurs données ont deux volumes Docker ; les paramètres et réglages du bot partagent le bind mount `./config`. Les langues Discord et Telegram restent configurables séparément.
- L’archive exacte de l’image précédente 0.3.1 reste conservée. SHA-256 des ZIP d’archives : amd64 `c16c55fcac85ee3c9b826190f014423b7a9c5a2be62adeaaba43e71941161883` ; arm64 `bae00702fe993c98eacb3fada738b69d5cda7d9921b140ef2bfe0e319597ff8d`.
- Les tags 0.3.1 et 0.4.0-kimsufi.1 ont été conservés.

## 0.4.0-kimsufi.1 — préversion Kimsufi validée et publiée le 28 décembre 2026

- Branche isolée : feature/kimsufi-catalog ; aucun changement sur main ou sur le tag d'image 0.3.1.
- Catalogue Kimsufi dynamique, variantes matérielles distinctes, alertes Discord/Telegram en français et anglais.
- Validation réussie : 13 tests Rust, formatage, Clippy, audit des dépendances, contrôles Docker amd64 et arm64, stabilité prolongée VPS, coupure/reprise réseau et arrêt propre. Le contrôle conteneur Kimsufi vérifie les observations VPS et Kimsufi, les variantes et la persistance après redémarrage.
- Contrôle API local en lecture seule réussi : 26 offres Kimsufi et 569 observations pour FR. Aucun message réel envoyé.
- Docker Compose de test validé : activation Kimsufi et volume dédié, langues héritées.
- Publication GHCR conditionnée au succès des tests Rust et Docker amd64/arm64 ; publication des artefacts exacts testés.
- Fichier docker-compose.kimsufi.yml : image de test, activation Kimsufi et volume d'état séparé pour préserver le volume stable.
- La version stable 0.3.1 et ses digests ci-dessous sont conservés. Aucune image précédente n'est remplacée.
- Commit de l’image testée : `2c677f57e342bf28aecd89a94cf665b6572ccd6d` ; tag Git : `v0.4.0-kimsufi.1`.
- Image publique : `ghcr.io/thana-teros/vps-checker:0.4.0-kimsufi.1` ; accès anonyme et téléchargement amd64 vérifiés par la CI.
- Digest multiarchitecture : `sha256:a9672604ab76038f001fb25f66416e2e7cc33eabc8ceb85e20f35012258db800`.
- Digest amd64 : `sha256:40e638dfd44992e3793483ef5357eeeb890f656ea5edcdc5d0f6abae3a548d60`.
- Digest arm64 : `sha256:2fd395fd968f914923ac42ad6f5109fb04bbb65b41fb8f176101f02721d92505`.
- Digest stable 0.3.1 revérifié après publication : inchangé (`sha256:331e7b0df07f77bd6785b8b8f29cf3c0781193057fabdf19549d5c363bbe51de`).
- Archives exactes CI conservées localement : ZIP amd64 `a0d64325a86b8032c6dbef8c915ba95ae4eb37d50da4a4b9dc75fffd686dcfcb`, ZIP arm64 `e8f471d8079dacac24e1a223c9a77c71e3b62fd3e243bc643b5bfd821739c769` (SHA-256).
- Configuration et liste ordonnée des couches des deux images comparées aux archives CI : identiques au registre.
- Le workflow supplémentaire déclenché par le tag Git a refusé à tort la republication en comparant un identifiant Docker au digest de configuration. Il n’a rien modifié. La comparaison utilise désormais le SHA-256 du fichier de configuration extrait de l’archive ; les tags Kimsufi sont exclus du workflow stable sur cette branche. La publication principale et son contrôle de téléchargement anonyme ont réussi.
- [Validation et publication GHCR](https://github.com/Thana-Teros/vps-checker/actions/runs/52270504204) · [Guide de test et retour arrière](docs/kimsufi-test.md).

## 0.3.1 — validée et publiée le 27 décembre 2026

- Licence du code original : GNU GPL version 3 ou ultérieure (`GPL-3.0-or-later`). Les licences des dépendances sont conservées et documentées individuellement dans `docs/licences-dependances.md` et `THIRD-PARTY-NOTICES.txt`.
- L'image comprend les licences du projet et les notices tierces. L'image distroless de base est épinglée à son digest et ses paquets sont recensés.
- Deux messages Discord réels de test ont été envoyés et observés, en français et en anglais. Les messages Telegram sont vérifiés par tests locaux sans envoi réel.
- Tag Git : `v0.3.1`, commit `1edada59b264739d0c556daa7c43d9ede06f1e38`.
- Image : `ghcr.io/thana-teros/vps-checker:0.3.1`.
- Digest multiarchitecture : `sha256:331e7b0df07f77bd6785b8b8f29cf3c0781193057fabdf19549d5c363bbe51de`.
- Digest amd64 : `sha256:6c31abf01693a5255f8e441a644b0da33c63db81213f52636eb19638820815b6`.
- Digest arm64 : `sha256:4ad59c60d0522c9f8c7e4e4fe3320709557e9e926edf89b4a71774f0606f4e66`.
- Visibilité du package GHCR passée à publique le 27 décembre 2026 ; le dépôt source reste privé.
- Vérifications réussies : neuf tests Rust, formatage, Clippy, audit des dépendances, compilation et contrôles Docker amd64 et arm64, copies des licences vérifiées, test prolongé, reprise réseau et arrêt propre.
- [Validation CI](https://github.com/Thana-Teros/vps-checker/actions/runs/52049569363) · [Publication GHCR](https://github.com/Thana-Teros/vps-checker/actions/runs/52052345716).
- Images 0.3.0 archivées depuis les artefacts CI exacts. SHA-256 des archives ZIP : amd64 `2ecdb5d7e8857024fc3c5567791f3083790511297d3f89c079882a642e401ae9`, arm64 `1df32b5748b698e2da803a3eb22b5a3450801fce0b7160603cbb379967e5a802`.

## 0.3.0 — validée et publiée le 27 décembre 2026

Alertes compactes en français et en anglais sur Discord et Telegram, liens vers les configurateurs et noms des localités. Le système, le stockage et les filiales sont précisés en cas de différence de disponibilité. Les langues peuvent être choisies séparément avec `DISCORD_LANGUAGE` et `TELEGRAM_LANGUAGE` et reprennent `NOTIFICATION_LANGUAGE` si elles sont vides.

- Tag Git : `v0.3.0`, commit `d38ab364b5b9024caa73691b7ec9d2d8ef5c1864`.
- Image : `ghcr.io/thana-teros/vps-checker:0.3.0`.
- Digest multiarchitecture : `sha256:4745e2715f1e2741698540f6960f3eafe2c420ed73a1b567ffae4c65d91d0970`.
- Digest amd64 : `sha256:307b46dc9654919ece291527037bf0749807f08770c144119e80959b6b7fa91f`.
- Digest arm64 : `sha256:deabaabc64897e8db27ceae9ee23af25d90b1aa0b03f245a523e04d9212bae65`.
- Images exactes 0.2.0 archivées localement, SHA-256 des archives CI ZIP : amd64 `64503e6b275a103a96103e23402addee8ff4546f8c0debb1633ccc0c93177b35`, arm64 `a39df6100d392ae96595ee07f9e193d4e342e219ae42caab48e611149eaf92e4`.
- Validation : neuf tests Rust, Clippy, audit des dépendances et images Docker amd64/arm64 réussis, avec test prolongé, coupure réseau et redémarrage. Notifications simulées, aucun envoi réel Discord ou Telegram.
- [Validation CI](https://github.com/Thana-Teros/vps-checker/actions/runs/52045235043) · [Publication GHCR](https://github.com/Thana-Teros/vps-checker/actions/runs/52047159780).
## 0.2.0 — validée et publiée le 27 décembre 2026

Alertes Discord restructurées, nom commercial complet du modèle et langues française et anglaise via `NOTIFICATION_LANGUAGE`. Les commandes et alertes Telegram conservent leur langue existante.

- Tag Git : `v0.2.0`, commit `ee33c130362fa0f4392db8e5890321bf9adee7fd`.
- Image : `ghcr.io/thana-teros/vps-checker:0.2.0`.
- Digest multiarchitecture : `sha256:2c08e03ee9c2e0f397312a195394698038a170c2d6347a7b06fe4f1e0ab551da`.
- Digest amd64 : `sha256:822cff7d99898e946b0c5884e038b70e44f8515722b1c3909c2d88f3e07e6abc`.
- Digest arm64 : `sha256:8835c84f77f8e2be2bb5f9f53a189f13290b1638aed214b1da41f472d5f9bd65`.
- Tests : huit tests Rust, Clippy, audit des dépendances, builds et tests Docker amd64 et arm64, simulation des trois modes de notification, test prolongé, interruption réseau et redémarrage réussis. Le test ciblé vérifie les embeds français et anglais et le nom complet du modèle. Aucun envoi réel Discord ou Telegram.
- [Validation GitHub Actions](https://github.com/Thana-Teros/vps-checker/actions/runs/52038162738) · [Publication GHCR](https://github.com/Thana-Teros/vps-checker/actions/runs/52040023396).
- Images 0.1.0 archivées localement depuis les artefacts CI exacts. SHA-256 des archives ZIP : amd64 `3b1630d7a04cdbaf903b1b12a01e624965df8eb16f2900724a0580decf8368ad`, arm64 `fb43fd71de5c9858220c0f759a07a285dacd66bd682e1e5f01fbd051d73e36fe`.

## 0.1.0 — validée et publiée le 26 décembre 2026

Première application Rust originale. Aucun livrable antérieur à archiver dans ce nouveau dépôt privé.

- Commit source validé : `ffd92fec5cf75a20c64d1d1ac77af8bb80e15d40`.
- Tag Git annoté : [`v0.1.0`](https://github.com/Thana-Teros/vps-checker/tree/v0.1.0), vérifié sur le dépôt distant.
- Image : `ghcr.io/thana-teros/vps-checker:0.1.0`, [package privé](https://github.com/Thana-Teros/vps-checker/pkgs/container/vps-checker).
- Digest du manifeste multiarchitecture : `sha256:62c59a59ea8ba83c85b72796b5557685f29b0621c39422c49d37c8d6cc5ef3ab`.
- Image Linux amd64 : `sha256:128289f20608ebe50fa862f2adcdd99fa006ca84177641878cbe4cf7389e0ceb`.
- Image Linux arm64 : `sha256:ebe61b149c042b13948f0fa2d340d1d04c8aa4798cb7ca62f7069636944b828d`.

### Fonctionnalités

- Surveillance OVHcloud avec découverte dynamique des modèles canoniques, filtres par filiale, modèle, datacenter, région, système et variante de stockage.
- Discord, Telegram ou les deux, avec surveillance et état durables, regroupement des transitions identiques par filiale, contrôle d'accès Telegram et reprises progressives.
- Docker non-root, volume d'état, healthcheck, arrêt SIGTERM/SIGINT, CI et publication conditionnée par la validation du commit exact. Les images publiées sont celles archivées et testées par la CI.

### Validation

| Contrôle | Résultat |
|---|---|
| Formatage Rust, Clippy avec avertissements bloquants, compilation | Réussis |
| Sept tests unitaires sous Rust 1.101.0, Windows et Linux | Réussis |
| Audit RustSec des dépendances Cargo.lock | Réussi, aucun avertissement signalé après remplacement de chrono |
| Discord seul, Telegram seul, simultané | Tests en mode simulation avec données OVHcloud réelles, réussis |
| Builds Linux amd64 et arm64, démarrage non-root, healthcheck, Compose | Réussis |
| Test prolongé mondial en Docker amd64 (20 échantillons à 30 s d'intervalle) | Réussi |
| Coupure réseau, reprise et redémarrage du conteneur, arrêt propre | Réussis |
| Contrôle du manifeste GHCR et visibilité privée | Réussis |

[Exécution CI de validation](https://github.com/Thana-Teros/vps-checker/actions/runs/52014606992) · [Publication GHCR](https://github.com/Thana-Teros/vps-checker/actions/runs/52016853768).

### Ressources mesurées

- Taille rapportée par Docker amd64 : 11 034 422 octets.
- Taille rapportée par Docker arm64 : 10 764 847 octets.
- RAM Docker amd64, surveillance mondiale : minimum 33,71 Mio, maximum 46,64 Mio, dernière mesure 46,57 Mio.
- CPU Docker amd64 : moyenne des 20 échantillons 0,1655 %, maximum mesuré 1,97 %. La RAM s'est stabilisée autour de 46,5 Mio sur la partie finale de l'essai, dont la durée ne permet pas d'établir une stabilité indéfinie.

### Couverture et limites

- 21 filiales, 13 codes de datacenters et 15 924 observations durant un cycle mondial réel. FR, CA et US ont chacune répondu avec 41 plans du catalogue.
- CZ, FI, LT : absence de modèles renvoyés pour les dix codes 2025/2027 testés. EU : HTTP 500. Ces quatre filiales demeurent non validées. Les détails figurent dans [docs/audit.md](docs/audit.md) et [docs/ovhcloud-api-verification.json](docs/ovhcloud-api-verification.json).
- Les trois modes ont été simulés. Aucun webhook ou bot réel n'a été utilisé. Les pages d'offres VPS officielles sont utilisées comme liens de référence, selon la filiale connue.
- Aucune commande de VPS ni aucun déploiement sur une infrastructure utilisateur effectué.
