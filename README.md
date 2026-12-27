Attempting to perform the InitializeDefaultDrives operation on the 'FileSystem' provider failed.
# VPS Checker

**Français · [English](#english)**

Application Rust autonome de surveillance des disponibilités OVHcloud, avec Discord et Telegram facultatifs. Elle n'utilise aucun identifiant OVHcloud et ne passe aucune commande.

Ce projet original a été conçu après analyse fonctionnelle de [nashdv/vps-checker](https://github.com/nashdv/vps-checker) et [Kolbeo/ovh-vps-checker-bot](https://github.com/Kolbeo/ovh-vps-checker-bot). Les deux dépôts étant sans licence de redistribution identifiée, aucun code de leurs implémentations n'est incorporé. Leurs auteurs sont crédités pour leurs projets et idées fonctionnelles.

## Déploiement

Version actuelle : **0.3.1**. Le package [GHCR](https://github.com/Thana-Teros/vps-checker/pkgs/container/vps-checker) est public et contient les images testées pour Linux amd64 et arm64. Aucune authentification GitHub n'est nécessaire pour les télécharger. Les digests et résultats sont consignés dans [VERSIONS.md](VERSIONS.md).

1. Copier `.env.example` vers `.env` puis configurer Discord, Telegram, ou les deux.
2. Démarrer avec Docker Compose.

```sh
cp .env.example .env
docker compose pull
docker compose up -d
docker compose logs -f
```

Le fichier Compose fixe le tag de version et monte le volume d'état sur `/data`. Conserver ce volume entre redémarrages. Les réglages des chats, instantanés des états et notifications en attente y sont persistés. Ne pas exécuter deux instances sur un même volume ou avec le même bot. Les secrets se trouvent uniquement dans les variables d'environnement de l'instance.

### Configuration

Renseigner `DISCORD_LANGUAGE=fr` et `TELEGRAM_LANGUAGE=en` dans `.env` pour choisir chaque langue indépendamment. Les valeurs acceptées sont `fr` et `en`. Une valeur vide reprend `NOTIFICATION_LANGUAGE`, qui vaut `en` par défaut. Les alertes affichent le modèle, son état, l'heure UTC et la localité, avec un lien vers le configurateur du modèle. Le système apparaît lorsque les états Linux et Windows diffèrent ou que l'état de l'autre système est inconnu. Les filiales et les variantes de stockage apparaissent lorsque leurs disponibilités diffèrent et restent distinguées dans les observations et les filtres. Les alertes enregistrées avant la mise à jour affichent ces précisions par précaution.

Les abréviations des localités observées sont BHS (Beauharnois), GRA (Gravelines), RBX (Roubaix), SBG (Strasbourg), LIM (Limburg), ERI (Erith), WAW (Varsovie), MIL (Milan), SGP (Singapour), SYD (Sydney), YNM (Mumbai), VIN (Vint Hill) et HIL (Hillsboro). Les codes non reconnus sont affichés tels que transmis par OVHcloud. Les préfixes des régions comprennent `ca-east` (Canada Est), `us-east` et `us-west` (États-Unis Est et Ouest), `eu-west`, `eu-central`, `eu-south`, `ap-southeast` et `ap-south`.

Les paramètres sont détaillés dans [`.env.example`](.env.example). Les modèles sont découverts à partir du catalogue public, par filiale, au démarrage et à chaque actualisation du catalogue (six heures par défaut, réglable par CATALOG_REFRESH_SECONDS, minimum cinq minutes). Avec WATCHED_MODELS=all, les nouveaux modèles canoniques détectés sont intégrés automatiquement sans mettre à jour l'application. Les états sont récupérés via l'API agrégée de datacenters. Les modèles historiques peuvent être spécifiés via leur code exact. Les alias `vps-1`, `vps-2` correspondent au numéro de modèle indépendamment de la génération.

`WATCHED_DATACENTERS` accepte les noms courts historiques ou les codes complets. `WATCHED_REGIONS` accepte les préfixes de codes géographiques, par exemple `eu-west`, `ca-east`, `ap` ou `us-east`. Sélectionner plusieurs valeurs avec des virgules ou utiliser `all`. L'absence de valeur signifie toutes.

- Discord seul : renseigner `DISCORD_WEBHOOK` et laisser les variables Telegram vides.
- Telegram seul : renseigner `TELEGRAM_BOT_TOKEN` et au moins un identifiant autorisé, laisser Discord vide.
- Les deux : renseigner les paramètres des deux canaux.
- Test sans émission : `DRY_RUN=true`.

Dans Telegram, `/start` liste les commandes. `/models`, `/systems`, `/datacenters`, `/regions` et `/subsidiaries` acceptent une liste ou `all`. `/settings` affiche les réglages, `/check` demande une actualisation et renvoie les dernières observations, `/watch` active les alertes du chat, `/stop` les désactive. Le moteur de stock est commun. Une demande de vérification respecte les limitations de fréquence et peut utiliser le dernier état valide si l'API est indisponible.

Les réponses API vides, invalides, inconnues ou contradictoires ne provoquent aucune disparition artificielle. Les variantes de stockage sont conservées dans la clé de disponibilité. Les changements identiques détectés durant un même cycle dans plusieurs filiales sont réunis dans une seule alerte, qui énumère les filiales concernées. Les liens inclus dans les alertes ciblent la page officielle VPS correspondant à la filiale lorsqu'elle est connue. Les horodatages sont en UTC.

La notification initiale est désactivée par défaut. Les notifications d'apparition et disparition sont paramétrables. Les files d'envoi Discord et Telegram sont indépendantes et persistantes. Si un envoi est confirmé par le service distant mais que le processus s'arrête avant la confirmation locale, un doublon exceptionnel est possible. Les API tierces n'offrent pas de transaction commune avec l'état local.

### Migration

Les anciennes variables `DISCORD_WEBHOOK`, `WATCHED_DATACENTERS`, `TELEGRAM_BOT_TOKEN`, `TELEGRAM_CHAT_ID`, `OVH_PLAN_CODE`, `OVH_OS`, `OVH_SUBSIDIARY` et `CHECK_INTERVAL_SECONDS` sont acceptées. Les nouvelles variables explicites prennent priorité. Le volume d'état est propre à l'application Rust, dont le premier cycle initialise les observations.

### Mise à jour et retour à une version

Éditer le tag explicite de l'image dans le Compose et utiliser `docker compose pull && docker compose up -d`. Conserver une sauvegarde du volume avant changement de version. Pour revenir en arrière, remettre l'ancien tag ou le digest enregistré dans VERSIONS.md et restaurer le volume correspondant si le format d'état a changé. Le package GHCR est public ; son accès reste indépendant de la visibilité du dépôt GitHub.

## Licence

Le code original de VPS Checker est distribué sous licence GNU GPL version 3 ou toute version ultérieure, identifiée par `GPL-3.0-or-later`. Le texte figure dans [LICENSE](LICENSE). Les dépendances conservent leurs licences et mentions respectives, répertoriées dans [l'inventaire des dépendances](docs/licences-dependances.md) et [les notices tierces](THIRD-PARTY-NOTICES.txt). Les fichiers de licence et de notices sont inclus dans l'image sous `/usr/share/doc/vps-checker/`.

## Développement

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
```

L'audit OVHcloud est documenté dans [docs/audit.md](docs/audit.md), avec les [résultats de vérification des filiales](docs/ovhcloud-api-verification.json).

## Architecture

- `config` : configuration, validation et compatibilité des variables.
- `ovh` : catalogue public et disponibilité agrégée par filiale.
- `model` : observations, systèmes et filtres.
- `state` : état local persistant et événements.
- `notify` : envois indépendants, délais progressifs et persistance.
- `telegram` : commandes autorisées et réglages par chat.
- `main` : orchestration asynchrone, arrêt et contrôle de santé.

## English

VPS Checker is an independent Rust application that monitors OVHcloud VPS availability and can send alerts to Discord and Telegram. It does not use OVHcloud credentials or place orders.

This original project was developed after a functional review of [nashdv/vps-checker](https://github.com/nashdv/vps-checker) and [Kolbeo/ovh-vps-checker-bot](https://github.com/Kolbeo/ovh-vps-checker-bot). No implementation code from those repositories is incorporated. Their authors are credited for their projects and functional ideas. VPS Checker is not affiliated with OVHcloud.

### Deployment

Current version: **0.3.1**. The [GHCR package](https://github.com/Thana-Teros/vps-checker/pkgs/container/vps-checker) is public and contains tested Linux amd64 and arm64 images. No GitHub authentication is needed to pull them. Image digests and validation results are recorded in [VERSIONS.md](VERSIONS.md).

1. Copy `.env.example` to `.env` and configure Discord, Telegram, or both.
2. Start the service with Docker Compose.

```sh
cp .env.example .env
docker compose pull
docker compose up -d
docker compose logs -f
```

The Compose file pins an explicit image version and mounts persistent state at `/data`. Keep this volume across restarts. Chat settings, stock snapshots, and pending notifications are stored there. Do not run two instances against the same volume or bot. Keep credentials in the instance environment and never commit `.env`.

### Configuration

Set `DISCORD_LANGUAGE=fr` and `TELEGRAM_LANGUAGE=en` in `.env` to choose each channel's language independently. Accepted values are `fr` and `en`. An empty value falls back to `NOTIFICATION_LANGUAGE`, which defaults to `en`. Alerts show the model, availability, UTC time, and location, with a link to the model configurator. The operating system is included when Linux and Windows availability differ or the other system's state is unknown. Subsidiaries and storage variants are included when their availability differs; they remain distinct in observations and filters. Alerts queued before an upgrade retain their earlier details.

Location abbreviations documented by the project include BHS (Beauharnois), GRA (Gravelines), RBX (Roubaix), SBG (Strasbourg), LIM (Limburg), ERI (Erith), WAW (Warsaw), MIL (Milan), SGP (Singapore), SYD (Sydney), YNM (Mumbai), VIN (Vint Hill), and HIL (Hillsboro). Unknown codes are displayed as provided by OVHcloud. Region prefixes include `ca-east`, `us-east`, `us-west`, `eu-west`, `eu-central`, `eu-south`, `ap-southeast`, and `ap-south`.

See [`.env.example`](.env.example) for all settings. Models are discovered from the public catalog by subsidiary at startup and on each catalog refresh. The default refresh interval is six hours; `CATALOG_REFRESH_SECONDS` sets another interval with a five-minute minimum. With `WATCHED_MODELS=all`, newly discovered canonical models are monitored without an application update. Availability is read from OVHcloud's aggregated datacenter API. Historical models can be selected by exact code; aliases such as `vps-1` and `vps-2` select a model number across generations.

`WATCHED_DATACENTERS` accepts historical short names or full codes. `WATCHED_REGIONS` accepts geographic code prefixes such as `eu-west`, `ca-east`, `ap`, or `us-east`. Use comma-separated values or `all`; an empty value means all.

- Discord only: set `DISCORD_WEBHOOK` and leave Telegram variables empty.
- Telegram only: set `TELEGRAM_BOT_TOKEN` and at least one authorized chat ID; leave Discord empty.
- Both: set the configuration for each channel.
- Test without sending: set `DRY_RUN=true`.

In Telegram, `/start` lists available commands. `/models`, `/systems`, `/datacenters`, `/regions`, and `/subsidiaries` accept a list or `all`. `/settings` shows chat settings, `/check` requests a refresh and returns recent observations, `/watch` enables alerts for the chat, and `/stop` disables them. The stock engine is shared. Manual checks respect rate limits and may use the last valid state when the API is unavailable.

Empty, invalid, unknown, or contradictory API responses do not create false removals. Storage variants are part of the availability key. Matching changes found across subsidiaries in one polling cycle are combined into one alert that lists the affected subsidiaries. Alert links target the official VPS page for the subsidiary when known. Timestamps are UTC.

Initial notifications are disabled by default. Availability and unavailability alerts can be configured. Discord and Telegram have separate persistent send queues. A rare duplicate is possible if a remote service accepts a message but the process stops before recording that confirmation locally; the external APIs do not provide a transaction shared with local state.

### Migration and upgrades

Legacy variables `DISCORD_WEBHOOK`, `WATCHED_DATACENTERS`, `TELEGRAM_BOT_TOKEN`, `TELEGRAM_CHAT_ID`, `OVH_PLAN_CODE`, `OVH_OS`, `OVH_SUBSIDIARY`, and `CHECK_INTERVAL_SECONDS` remain supported. Explicit newer variables take precedence. The Rust application uses its own state volume; its first polling cycle initializes observations.

Change the explicit image tag in Compose, then run `docker compose pull` and `docker compose up -d`. Back up the state volume before upgrading. To roll back, restore the previous tag or digest recorded in VERSIONS.md, and restore the matching volume backup if the state format changed. The GHCR package is public; its visibility is independent from the GitHub repository.

### License

VPS Checker's original code is licensed under the GNU General Public License version 3 or any later version (`GPL-3.0-or-later`). The license text is in [LICENSE](LICENSE). Dependencies retain their own licenses and notices, listed in the [dependency license inventory](docs/licences-dependances.md) and [third-party notices](THIRD-PARTY-NOTICES.txt). These license and notice files are also included in the image at `/usr/share/doc/vps-checker/`.

### Development

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
```

The OVHcloud API review is documented in [docs/audit.md](docs/audit.md), with [subsidiary verification results](docs/ovhcloud-api-verification.json).

### Architecture

- `config`: configuration, validation, and environment variable compatibility.
- `ovh`: public catalog and aggregated availability by subsidiary.
- `model`: observations, operating systems, and filters.
- `state`: persisted state and events.
- `notify`: independent sending, backoff, and persistence.
- `telegram`: authorized commands and per-chat settings.
- `main`: async orchestration, shutdown, and health checks.

### Contributing and security

See [CONTRIBUTING.md](CONTRIBUTING.md) before submitting changes. For security reports, use GitHub's private vulnerability reporting feature when enabled. Do not post credentials, webhook URLs, or exploitable details in a public issue.


