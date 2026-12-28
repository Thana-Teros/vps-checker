# VPS Checker

**Français · [English](#english)**

VPS Checker surveille les disponibilités des VPS OVHcloud et des serveurs dédiés des gammes Eco et Bare Metal, et envoie les changements sur Discord, Telegram, ou les deux. L'application est écrite en Rust, se déploie avec Docker Compose et ne demande aucun identifiant OVHcloud.

> VPS Checker est un projet indépendant, sans affiliation avec OVHcloud.

Ce projet original s'appuie sur une analyse fonctionnelle de [nashdv/vps-checker](https://github.com/nashdv/vps-checker) et [Kolbeo/ovh-vps-checker-bot](https://github.com/Kolbeo/ovh-vps-checker-bot). Aucun code de leurs implémentations n'est incorporé ; leurs auteurs sont crédités pour leurs projets et idées fonctionnelles.

## Sommaire

- [Fonctionnalités](#fonctionnalités)
- [Démarrage rapide](#démarrage-rapide)
- [Catalogues Eco et Bare Metal](#catalogues-eco-et-bare-metal)
- [Catalogue Kimsufi](#catalogue-kimsufi)
- [Configuration](#configuration)
- [Format des notifications](#format-des-notifications)
- [Commandes Telegram](#commandes-telegram)
- [Modèles et localisations](#modèles-et-localisations)
- [Fonctionnement et données](#fonctionnement-et-données)
- [Mise à jour et retour arrière](#mise-à-jour-et-retour-arrière)
- [Migration](#migration)
- [Licence et développement](#licence-et-développement)
- [Architecture](#architecture)
- [English](#english)

## Fonctionnalités

- Surveille les disponibilités OVHcloud et découvre le catalogue des modèles automatiquement.
- Envoie les alertes à Discord, Telegram ou aux deux.
- Permet de choisir une langue par canal : français ou anglais.
- Filtre les alertes par modèle, système, datacenter, région et filiale.
- Conserve les données VPS, Kimsufi et les autres serveurs dédiés dans trois volumes, avec les réglages communs dans un bind mount.
- Ne passe aucune commande et n'utilise pas d'identifiants OVHcloud.

## Démarrage rapide

La version actuelle est **0.5.0**. L'image publique pour Linux amd64 et arm64 est publiée dans [GHCR](https://github.com/Thana-Teros/vps-checker/pkgs/container/vps-checker). Aucun `docker login` n'est nécessaire. Les digests et les vérifications de la version sont consignés dans [VERSIONS.md](VERSIONS.md).

### 1. Préparer la configuration

```sh
mkdir -p config
cp .env.example config/.env
```

Ouvrir ensuite `config/.env` et renseigner au moins un canal de notification. Ce fichier contient les secrets des webhooks et du bot ; le dossier `config` est exclu de Git.

### 2. Préparer les droits et démarrer VPS Checker

```sh
sudo chown 65532:"$(id -g)" config config/.env
sudo chmod 2770 config
sudo chmod 660 config/.env
docker compose pull
docker compose up -d
docker compose logs -f
```

Le conteneur utilise l’UID/GID 65532 et doit pouvoir écrire dans `config`. Les modifications ultérieures de `config/.env` peuvent se faire avec `sudo`. Le service démarre en arrière-plan. `docker compose logs -f` affiche les journaux en direct ; quitter cet affichage avec `Ctrl+C` ne stoppe pas le conteneur.

## Catalogues Eco et Bare Metal

Les nouvelles gammes sont désactivées par défaut. Dans `config/.env`, passer les réglages voulus à `true` indépendamment des VPS et de Kimsufi :

| Gamme | Réglage | Préfixe de modèle |
| --- | --- | --- |
| So you Start | `ENABLE_SO_YOU_START` | `sys:` |
| Rise | `ENABLE_RISE` | `rise:` |
| Advance | `ENABLE_ADVANCE` | `advance:` |
| Game | `ENABLE_GAME` | `game:` |
| Scale | `ENABLE_SCALE` | `scale:` |
| High Grade (HCI, SAP, AI, STOR, SDS) | `ENABLE_HIGH_GRADE` | `high-grade:` |
| Infrastructure (anciennes offres) | `ENABLE_INFRA` | `infra:` |
| Autres gammes dédiées découvertes | `ENABLE_OTHER_DEDICATED` | `other-dedicated:` |

Le catalogue est actualisé automatiquement. Les variantes matérielles sont suivies séparément.

**Pourquoi certaines références sont-elles absentes ?** Le catalogue commercial et l'[API de disponibilité des serveurs dédiés](https://developers.ca.ovhcloud.com/reference/bare-metal-cloud/dedicated-servers/availability-ordering/) sont deux sources distinctes. Une référence peut figurer dans le catalogue OVHcloud sans être retournée par l'API de stock pour la filiale, la localisation ou la configuration matérielle concernée. Lorsqu'aucune observation n'est fournie, ou lorsque l'état vaut `unknown` ou `comingSoon`, VPS Checker ne crée pas de nouvelle observation et ne déclenche pas d'alerte d'indisponibilité. Une observation antérieure éventuelle est conservée jusqu'à la prochaine réponse exploitable. Par conséquent, une référence absente de la surveillance ne signifie pas nécessairement qu'elle est épuisée. Par exemple, des offres High Grade et anciennes références américaines étaient présentes dans le catalogue mais absentes de l'API de stock lors des vérifications.

Les anciennes offres Infrastructure possèdent leur propre réglage. Les autres références commerciales, notamment certaines anciennes promotions américaines (BF21, BFSTOR21, BFGAME, BV), peuvent être surveillées avec `ENABLE_OTHER_DEDICATED=true`.

Le troisième volume `vps-checker-dedicated-data` est monté sous `/data-dedicated` et conserve ses données lorsque des gammes sont désactivées. Les langues Discord et Telegram restent indépendantes. Ces gammes sont incluses dans la version stable 0.5.0.

## Catalogue Kimsufi

Activer `ENABLE_KIMSUFI=true` dans `config/.env` pour ajouter les serveurs dédiés Kimsufi aux VPS. Le catalogue est découvert automatiquement et actualisé avec `CATALOG_REFRESH_SECONDS`. Kimsufi est disponible depuis la version 0.4.0. Il est désactivé par défaut pour conserver le comportement des installations VPS existantes. Les réglages `ENABLE_VPS` et `ENABLE_KIMSUFI` sont indépendants. Le fichier facultatif `docker-compose.kimsufi.yml` active Kimsufi avec les mêmes stockages que le Compose principal. Voir [le guide Kimsufi et de migration](docs/kimsufi-test.md).

`WATCHED_MODELS=all` surveille toutes les gammes activées. Pour sélectionner des offres, utiliser les codes Kimsufi préfixés par `kimsufi:` (par exemple `kimsufi:24sk10`) et conserver les codes VPS voulus dans la même liste. La commande Telegram `/models` accepte aussi ces codes. Les filtres de localité, région et filiale sont communs à toutes les gammes. Le filtre de système concerne uniquement les VPS : les stocks de serveurs dédiés ne donnent pas de disponibilité Linux/Windows.

Les variantes matérielles sont suivies séparément et leur identifiant est ajouté aux alertes pour distinguer les offres. Les délais `1H-high`, `1H-low` et les délais numériques en heures indiquent une disponibilité ; les valeurs inconnues et `comingSoon` ne produisent pas de disparition artificielle. Discord et Telegram reprennent leur langue configurée indépendamment.

Inspiration fonctionnelle : [TheoBrigitte/kimsufi-notifier](https://github.com/TheoBrigitte/kimsufi-notifier), sous licence MIT. Cette intégration est écrite en Rust sans ajouter de dépendance.

## Configuration

Les réglages se trouvent dans `config/.env`. Un ancien `.env` à la racine reste accepté ; `config/.env` prend priorité si les deux existent. Docker Compose 2.24 ou ultérieur est requis. La liste complète avec les valeurs par défaut est dans [`.env.example`](.env.example).

### Canaux et langues

| Variable | Rôle | Valeur |
| --- | --- | --- |
| `DISCORD_WEBHOOK` | URL du webhook Discord | Vide par défaut |
| `TELEGRAM_BOT_TOKEN` | Jeton du bot Telegram | Vide par défaut |
| `TELEGRAM_ALLOWED_CHAT_IDS` | Identifiants de chats ou groupes autorisés, séparés par des virgules | Vide |
| `TELEGRAM_ALLOWED_USER_IDS` | Identifiants d'utilisateurs autorisés, séparés par des virgules | Vide |
| `TELEGRAM_CHAT_ID` | Chat Telegram autorisé et surveillé automatiquement | Facultatif |
| `NOTIFICATION_LANGUAGE` | Langue de repli | `en` |
| `DISCORD_LANGUAGE` | Langue des messages Discord | Vide : reprend la langue de repli |
| `TELEGRAM_LANGUAGE` | Langue des messages Telegram | Vide : reprend la langue de repli |

Valeurs de langue acceptées : `fr` et `en`. Chaque canal peut donc avoir sa propre langue. Par exemple :

```dotenv
NOTIFICATION_LANGUAGE=en
DISCORD_LANGUAGE=fr
TELEGRAM_LANGUAGE=en
```

Avec cette configuration, Discord reçoit les textes français et Telegram les textes anglais.

### Modèles et zones surveillés

| Variable | Ce qu'elle filtre | Exemple |
| --- | --- | --- |
| `ENABLE_VPS` | Active le catalogue VPS (`true` par défaut) | `false` |
| `ENABLE_KIMSUFI` | Active le catalogue Kimsufi (`false` par défaut) | `true` |
| `WATCHED_MODELS` | Codes exacts ou alias de modèles | `vps-2027-model3,vps-2` |
| `WATCHED_SYSTEMS` | Systèmes d'exploitation | `linux,windows` |
| `WATCHED_DATACENTERS` | Codes ou anciens noms courts de datacenters | `BHS,SGP` |
| `WATCHED_REGIONS` | Préfixes de régions | `ca-east,eu-west` |
| `OVH_SUBSIDIARIES` | Filiales OVHcloud | `FR,CA,SG` |

Les autres interrupteurs indépendants et préfixes de modèles figurent dans la section [Catalogues Eco et Bare Metal](#catalogues-eco-et-bare-metal). Par exemple, `WATCHED_MODELS=rise:24rise01-v2,scale:26scaleamd01-v4` sélectionne deux références exactes.

Pour chaque filtre, `all` ou une valeur vide signifie qu'aucune sélection supplémentaire n'est appliquée. Les valeurs multiples sont séparées par des virgules. Les alias comme `vps-2` sélectionnent le numéro de modèle pour toutes les générations ; un code exact permet de cibler une génération particulière.

### Fréquence et notifications

| Variable | Valeur par défaut | Description |
| --- | --- | --- |
| `CHECK_INTERVAL_SECONDS` | `120` | Délai entre deux contrôles ; minimum 30 secondes |
| `CATALOG_REFRESH_SECONDS` | `21600` | Délai de redécouverte des modèles ; minimum 300 secondes |
| `AUTO_START` | `true` | Active la surveillance automatique au lancement |
| `NOTIFY_INITIAL` | `false` | Envoie ou non un état initial au démarrage |
| `NOTIFY_APPEARANCE` | `true` | Alerte lorsqu'une offre devient disponible |
| `NOTIFY_DISAPPEARANCE` | `true` | Alerte lorsqu'une offre devient indisponible |
| `DRY_RUN` | `false` | Lance les contrôles sans envoyer de messages |

Au moins un canal doit être configuré, sauf avec `DRY_RUN=true`. Pour ne pas utiliser Telegram, laisser ses variables vides ; il en va de même pour Discord. Telegram exige au moins un identifiant autorisé.

## Format des notifications

Les alertes indiquent directement le statut, le modèle, l'heure UTC et la localité. Le lien du modèle VPS renvoie au configurateur OVHcloud. Les liens des serveurs dédiés ouvrent leur catalogue officiel avec le code du modèle dans leur URL.

**Exemple français**

> VPS OVHcloud — disponible<br>
> VPS-2 2027 — disponible à 14:32:08<br>
> Beauharnois [BHS] (ca-east)

**English example**

> OVHcloud VPS — available<br>
> VPS-2 2027 — available at 14:32:08<br>
> Beauharnois [BHS] (ca-east)

Le système d'exploitation est ajouté lorsqu'il faut distinguer Linux et Windows ou lorsque l'état d'un système est inconnu. Les filiales et le stockage sont précisés quand ils changent le résultat de disponibilité.

## Commandes Telegram

Envoyer `/start` ou `/help` au bot pour afficher l'aide. Les commandes sont limitées aux utilisateurs et chats autorisés dans la configuration.

| Commande | Action |
| --- | --- |
| `/settings` | Affiche les filtres et l'état de la surveillance |
| `/models <codes\|all>` | Modifie les modèles surveillés |
| `/systems <linux,windows\|all>` | Modifie les systèmes surveillés |
| `/datacenters <codes\|all>` | Modifie les datacenters surveillés |
| `/regions <préfixes\|all>` | Modifie les régions surveillées |
| `/subsidiaries <codes\|all>` | Modifie les filiales surveillées |
| `/check` | Demande un contrôle et renvoie les observations récentes |
| `/watch` | Active la surveillance pour ce chat |
| `/stop` | Arrête les alertes pour ce chat |
| `/id` | Affiche l'identifiant du chat |

Les changements effectués avec les commandes Telegram sont propres au chat et enregistrés dans le bind mount de configuration.

## Modèles et localisations

Le catalogue public OVHcloud est relu au démarrage et à chaque actualisation. Le délai par défaut est de six heures (`CATALOG_REFRESH_SECONDS=21600`). Avec `WATCHED_MODELS=all`, les nouveaux modèles canoniques découverts sont pris en compte sans mise à jour de l'application. Les codes historiques précis restent utilisables dans `WATCHED_MODELS`.

Les abréviations de localités connues sont :

| Code | Localité | Code | Localité |
| --- | --- | --- | --- |
| BHS | Beauharnois | GRA | Gravelines |
| RBX | Roubaix | SBG | Strasbourg |
| LIM | Limburg | ERI | Erith |
| WAW | Varsovie | MIL | Milan |
| SGP | Singapour | SYD | Sydney |
| YNM | Mumbai | VIN | Vint Hill |
| HIL | Hillsboro | | |

Le code de région apparaît entre parenthèses après la localité. Exemples de préfixes : `ca-east` (Canada Est), `us-east` et `us-west` (États-Unis), `eu-west`, `eu-central`, `eu-south`, `ap-southeast` et `ap-south`. Si OVHcloud renvoie une localité inconnue, son code est affiché tel quel.

## Fonctionnement et données

- VPS Checker interroge le catalogue public et l'API agrégée de disponibilité d'OVHcloud ; aucun compte OVHcloud n'est requis.
- Les réponses vides, invalides ou contradictoires ne sont pas traitées comme une disparition de stock.
- Les variantes Linux, Windows et stockage restent distinctes dans le suivi.
- Les changements identiques observés dans plusieurs filiales au cours d'un cycle sont regroupés dans une alerte.
- Les files d'envoi Discord et Telegram sont séparées et persistantes. Un doublon reste possible si le service distant accepte un message juste avant un arrêt du processus.

Docker Compose monte trois volumes de données : `vps-checker-state` sous `/data` pour les VPS, `vps-checker-kimsufi-data` sous `/data-kimsufi` pour Kimsufi et `vps-checker-dedicated-data` sous `/data-dedicated` pour les autres gammes. Le dossier hôte `./config` est monté sous `/config` et contient les paramètres et les réglages communs du bot. Chaque catalogue peut être désactivé sans effacer ses observations ou ses alertes en attente. Ne pas partager les stockages ou le même bot entre plusieurs instances.

Après une première installation ou une migration depuis une autre application, le premier cycle initialise les observations. Les alertes déjà en attente avant la mise à jour peuvent conserver leur ancien format.

## Mise à jour et retour arrière

Pour passer de 0.4.0 à 0.5.0, conserver les volumes et le dossier `config` existants. Reprendre le nouveau Compose (tag 0.5.0 et volume `vps-checker-dedicated-data:/data-dedicated`), ajouter les variables des gammes souhaitées dans le fichier `config/.env` sans écraser les secrets ou les filtres, puis exécuter :

```sh
docker compose pull
docker compose up -d
```

Sauvegarder le dossier `config` et les trois volumes avant une mise à jour. Pour revenir en arrière, remettre l'ancien tag ou le digest indiqué dans [VERSIONS.md](VERSIONS.md). Si le format de l'état a changé, restaurer aussi la sauvegarde du volume associée à cette version.

## Migration

Les anciennes variables `DISCORD_WEBHOOK`, `WATCHED_DATACENTERS`, `TELEGRAM_BOT_TOKEN`, `TELEGRAM_CHAT_ID`, `OVH_PLAN_CODE`, `OVH_OS`, `OVH_SUBSIDIARY` et `CHECK_INTERVAL_SECONDS` restent acceptées. Les nouveaux réglages explicites prennent priorité lorsqu'ils sont définis.

## Licence et développement

Le code original est distribué sous licence [GNU GPL-3.0-or-later](LICENSE). Les dépendances conservent leurs licences d'origine ; leur inventaire se trouve dans [docs/licences-dependances.md](docs/licences-dependances.md), et leurs textes dans [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt). Ces fichiers sont aussi présents dans l'image Docker sous `/usr/share/doc/vps-checker/`.

Pour contribuer, consulter [CONTRIBUTING.md](CONTRIBUTING.md). Les vérifications OVHcloud sont décrites dans [docs/audit.md](docs/audit.md) et [docs/ovhcloud-api-verification.json](docs/ovhcloud-api-verification.json).

Commandes utiles pour le développement :

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
```

Pour un signalement de sécurité, utiliser le signalement privé GitHub lorsqu'il est disponible. Ne pas publier de jeton, webhook ou détail exploitable dans une issue publique.

### Architecture

- `config` : validation de la configuration et compatibilité des variables.
- `ovh` : catalogue public et disponibilité agrégée par filiale.
- `model` : observations, systèmes et filtres.
- `state` : état persistant et événements.
- `notify` : envois, délais progressifs et files persistantes.
- `telegram` : commandes autorisées et réglages par chat.
- `main` : orchestration, arrêt et contrôle de santé.

---

## English

VPS Checker monitors OVHcloud VPS and Eco and Bare Metal dedicated server availability, and sends changes to Discord, Telegram, or both. It is written in Rust, runs with Docker Compose, and does not require OVHcloud credentials.

> VPS Checker is an independent project and is not affiliated with OVHcloud.

This original project was developed after a functional review of [nashdv/vps-checker](https://github.com/nashdv/vps-checker) and [Kolbeo/ovh-vps-checker-bot](https://github.com/Kolbeo/ovh-vps-checker-bot). No implementation code from those repositories is included; their authors are credited for their projects and functional ideas.

## Contents

- [Features](#features)
- [Quick start](#quick-start)
- [Eco and Bare Metal catalogs](#eco-and-bare-metal-catalogs)
- [Kimsufi catalog](#kimsufi-catalog)
- [Configuration](#configuration-1)
- [Notification format](#notification-format)
- [Telegram commands](#telegram-commands)
- [Models and locations](#models-and-locations)
- [Operation and data](#operation-and-data)
- [Upgrade and rollback](#upgrade-and-rollback)
- [Migration](#migration-1)
- [License and development](#license-and-development)
- [Architecture](#architecture-1)

## Features

- Monitors OVHcloud availability and discovers the model catalog automatically.
- Sends alerts to Discord, Telegram, or both.
- Lets each channel use English or French independently.
- Filters by model, operating system, datacenter, region, and OVHcloud subsidiary.
- Stores VPS, Kimsufi and other dedicated-server data in three volumes, with shared bot settings in a bind mount.
- Does not place orders or use OVHcloud credentials.

## Quick start

The current version is **0.5.0**. The public [GHCR image](https://github.com/Thana-Teros/vps-checker/pkgs/container/vps-checker) supports Linux amd64 and arm64. No `docker login` is needed. Image digests and release checks are listed in [VERSIONS.md](VERSIONS.md).

### 1. Prepare the configuration

```sh
mkdir -p config
cp .env.example config/.env
```

Edit `config/.env` and configure at least one notification channel. This file contains webhook and bot secrets; the config directory is excluded from Git.

### 2. Start VPS Checker

```sh
sudo chown 65532:"$(id -g)" config config/.env
sudo chmod 2770 config
sudo chmod 660 config/.env
docker compose pull
docker compose up -d
docker compose logs -f
```

The container runs as UID/GID 65532 and needs write access to the config directory. The service runs in the background. `docker compose logs -f` follows live logs; pressing `Ctrl+C` exits the log display without stopping the container.

## Eco and Bare Metal catalogs

New ranges are disabled by default. Enable each range independently in `config/.env`:

| Range | Setting | Model prefix |
| --- | --- | --- |
| So you Start | `ENABLE_SO_YOU_START` | `sys:` |
| Rise | `ENABLE_RISE` | `rise:` |
| Advance | `ENABLE_ADVANCE` | `advance:` |
| Game | `ENABLE_GAME` | `game:` |
| Scale | `ENABLE_SCALE` | `scale:` |
| High Grade (HCI, SAP, AI, STOR, SDS) | `ENABLE_HIGH_GRADE` | `high-grade:` |
| Infrastructure (legacy offers) | `ENABLE_INFRA` | `infra:` |
| Other discovered dedicated ranges | `ENABLE_OTHER_DEDICATED` | `other-dedicated:` |

Catalogs refresh automatically. Hardware variants are tracked separately.

**Why are some references missing?** The commercial catalog and the [dedicated server availability API](https://developers.ca.ovhcloud.com/reference/bare-metal-cloud/dedicated-servers/availability-ordering/) are separate data sources. A reference may appear in the OVHcloud catalog without being returned by the stock API for a subsidiary, location or hardware configuration. When no observation is provided, or when the status is `unknown` or `comingSoon`, VPS Checker does not create a new observation or send an unavailability alert. Any previous observation remains cached until a usable response is received. Therefore, a reference missing from monitoring is not necessarily sold out. For example, some High Grade and legacy US references appeared in the catalog but were absent from the stock API during verification.

Legacy Infrastructure offers have their own setting. Other commercial references, including certain older US promotions (BF21, BFSTOR21, BFGAME, BV), can be monitored with `ENABLE_OTHER_DEDICATED=true`.

The third volume `vps-checker-dedicated-data` is mounted at `/data-dedicated` and retains state when ranges are disabled. Discord and Telegram languages remain independent. These ranges are included in stable version 0.5.0.

## Kimsufi catalog

Set `ENABLE_KIMSUFI=true` in `config/.env` to add dedicated Kimsufi servers alongside VPS monitoring. Models are discovered automatically and refreshed with `CATALOG_REFRESH_SECONDS`. Kimsufi has been included since version 0.4.0 and stays disabled by default to preserve existing VPS-only installations. The `ENABLE_VPS` and `ENABLE_KIMSUFI` switches are independent. The optional `docker-compose.kimsufi.yml` override enables Kimsufi with the same storage layout as the main Compose file. See [the Kimsufi and migration guide](docs/kimsufi-test.md).

`WATCHED_MODELS=all` monitors all enabled ranges. To select specific offers, prefix exact Kimsufi codes with `kimsufi:` (for example `kimsufi:24sk10`) and include the VPS codes you want in the same list. Telegram `/models` accepts the same codes. Location, region and subsidiary filters apply to all enabled ranges. System filters apply only to VPS; dedicated server stock does not report Linux/Windows availability.

Hardware variants remain distinct and their identifier appears in alerts. `1H-high`, `1H-low` and numeric hourly delivery values indicate availability. Unknown values and `comingSoon` do not create false stock removals. Discord and Telegram keep their independently configured languages.

Functional inspiration: [TheoBrigitte/kimsufi-notifier](https://github.com/TheoBrigitte/kimsufi-notifier), licensed under MIT. This integration is written in Rust without new dependencies.

## Configuration

Settings live in `config/.env`. A legacy root `.env` is also supported; `config/.env` takes precedence when both exist. Docker Compose 2.24 or later is required. The full list and defaults are in [`.env.example`](.env.example).

### Channels and languages

| Variable | Purpose | Value |
| --- | --- | --- |
| `DISCORD_WEBHOOK` | Discord webhook URL | Empty by default |
| `TELEGRAM_BOT_TOKEN` | Telegram bot token | Empty by default |
| `TELEGRAM_ALLOWED_CHAT_IDS` | Allowed chat or group IDs, comma-separated | Empty |
| `TELEGRAM_ALLOWED_USER_IDS` | Allowed user IDs, comma-separated | Empty |
| `TELEGRAM_CHAT_ID` | Allowed chat that is monitored automatically | Optional |
| `NOTIFICATION_LANGUAGE` | Fallback language | `en` |
| `DISCORD_LANGUAGE` | Discord message language | Empty: use fallback |
| `TELEGRAM_LANGUAGE` | Telegram message language | Empty: use fallback |

Supported language values are `fr` and `en`. Each channel can use a different language:

```dotenv
NOTIFICATION_LANGUAGE=en
DISCORD_LANGUAGE=fr
TELEGRAM_LANGUAGE=en
```

With this configuration, Discord messages are in French and Telegram messages are in English.

### Watched models and locations

| Variable | Filter | Example |
| --- | --- | --- |
| `ENABLE_VPS` | Enable the VPS catalog (default: `true`) | `false` |
| `ENABLE_KIMSUFI` | Enable the Kimsufi catalog (default: `false`) | `true` |
| `WATCHED_MODELS` | Exact model codes or model aliases | `vps-2027-model3,vps-2` |
| `WATCHED_SYSTEMS` | Operating systems | `linux,windows` |
| `WATCHED_DATACENTERS` | Datacenter codes or legacy short names | `BHS,SGP` |
| `WATCHED_REGIONS` | Region prefixes | `ca-east,eu-west` |
| `OVH_SUBSIDIARIES` | OVHcloud subsidiaries | `FR,CA,SG` |

The remaining independent range switches and model prefixes are listed in [Eco and Bare Metal catalogs](#eco-and-bare-metal-catalogs). For example, `WATCHED_MODELS=rise:24rise01-v2,scale:26scaleamd01-v4` selects two exact references.

For each filter, `all` or an empty value means no additional selection. Separate multiple values with commas. Aliases such as `vps-2` select a model number across generations; use an exact code to target one generation.

### Polling and notifications

| Variable | Default | Description |
| --- | --- | --- |
| `CHECK_INTERVAL_SECONDS` | `120` | Time between checks; minimum 30 seconds |
| `CATALOG_REFRESH_SECONDS` | `21600` | Catalog rediscovery interval; minimum 300 seconds |
| `AUTO_START` | `true` | Start automatic monitoring on launch |
| `NOTIFY_INITIAL` | `false` | Send an initial state at startup |
| `NOTIFY_APPEARANCE` | `true` | Alert when an offer becomes available |
| `NOTIFY_DISAPPEARANCE` | `true` | Alert when an offer becomes unavailable |
| `DRY_RUN` | `false` | Check availability without sending messages |

At least one channel is required unless `DRY_RUN=true`. Leave the unused channel's variables empty. Telegram requires at least one allowed ID.

## Notification format

Alerts show the status, model, UTC time, and location. VPS model links open the OVHcloud configurator. Dedicated server links open their official catalog with the model code in the URL.

**French example**

> VPS OVHcloud — disponible<br>
> VPS-2 2027 — disponible à 14:32:08<br>
> Beauharnois [BHS] (ca-east)

**English example**

> OVHcloud VPS — available<br>
> VPS-2 2027 — available at 14:32:08<br>
> Beauharnois [BHS] (ca-east)

The operating system is included when Linux and Windows need to be distinguished or when one system's state is unknown. Subsidiary and storage details are included when they change availability.

## Telegram commands

Send `/start` or `/help` to the bot to see its help. Commands are limited to users and chats allowed in the configuration.

| Command | Action |
| --- | --- |
| `/settings` | Show filters and monitoring status |
| `/models <codes\|all>` | Change watched models |
| `/systems <linux,windows\|all>` | Change watched systems |
| `/datacenters <codes\|all>` | Change watched datacenters |
| `/regions <prefixes\|all>` | Change watched regions |
| `/subsidiaries <codes\|all>` | Change watched subsidiaries |
| `/check` | Request a check and return recent observations |
| `/watch` | Enable monitoring for this chat |
| `/stop` | Stop alerts for this chat |
| `/id` | Show the chat ID |

Telegram command changes apply to that chat and are stored in the configuration bind mount.

## Models and locations

The public OVHcloud catalog is read at startup and on each refresh. The default interval is six hours (`CATALOG_REFRESH_SECONDS=21600`). With `WATCHED_MODELS=all`, newly discovered canonical models are monitored without an application update. Exact historical model codes can still be used in `WATCHED_MODELS`.

Known location abbreviations:

| Code | Location | Code | Location |
| --- | --- | --- | --- |
| BHS | Beauharnois | GRA | Gravelines |
| RBX | Roubaix | SBG | Strasbourg |
| LIM | Limburg | ERI | Erith |
| WAW | Warsaw | MIL | Milan |
| SGP | Singapore | SYD | Sydney |
| YNM | Mumbai | VIN | Vint Hill |
| HIL | Hillsboro | | |

The region code follows the location in parentheses. Examples include `ca-east` (Eastern Canada), `us-east` and `us-west` (United States), `eu-west`, `eu-central`, `eu-south`, `ap-southeast`, and `ap-south`. Unknown locations are displayed with the code returned by OVHcloud.

## Operation and data

- VPS Checker reads the public catalog and OVHcloud's aggregated availability API; no OVHcloud account is required.
- Empty, invalid, or contradictory API responses do not count as stock removals.
- Linux, Windows, and storage variants remain distinct in monitoring.
- Matching changes observed across subsidiaries in one polling cycle are grouped into one alert.
- Discord and Telegram have separate persistent send queues. A duplicate is possible if a remote service accepts a message just before the process stops.

Docker Compose mounts three data volumes: `vps-checker-state` at `/data` for VPS, `vps-checker-kimsufi-data` at `/data-kimsufi` for Kimsufi, and `vps-checker-dedicated-data` at `/data-dedicated` for other ranges. The host directory `./config` is bind-mounted at `/config` for shared bot parameters and persisted settings. Disabling a catalog preserves its observations and pending alerts. Do not share storage or a Telegram bot across instances.

After a first install or migration from another application, the first polling cycle initializes observations. Alerts already queued before an upgrade may retain their earlier format.

## Upgrade and rollback

To upgrade from 0.4.0 to 0.5.0, keep the existing volumes and `config` directory. Use the updated Compose file (tag 0.5.0 and `vps-checker-dedicated-data:/data-dedicated` volume), add the desired range switches to `config/.env` without overwriting secrets or filters, then run:

```sh
docker compose pull
docker compose up -d
```

Back up the config directory and all three data volumes before upgrading. To roll back, restore the previous tag or image digest listed in [VERSIONS.md](VERSIONS.md). If the state format changed, also restore the volume backup for that version.

## Migration

Legacy variables `DISCORD_WEBHOOK`, `WATCHED_DATACENTERS`, `TELEGRAM_BOT_TOKEN`, `TELEGRAM_CHAT_ID`, `OVH_PLAN_CODE`, `OVH_OS`, `OVH_SUBSIDIARY`, and `CHECK_INTERVAL_SECONDS` remain supported. Explicit newer settings take precedence when set.

## License and development

The original code is distributed under the [GNU GPL-3.0-or-later](LICENSE). Dependencies keep their original licenses; see the [dependency license inventory](docs/licences-dependances.md) and [third-party notices](THIRD-PARTY-NOTICES.txt). These files are also included in the Docker image under `/usr/share/doc/vps-checker/`.

See [CONTRIBUTING.md](CONTRIBUTING.md) before contributing. OVHcloud checks are documented in [docs/audit.md](docs/audit.md) and [docs/ovhcloud-api-verification.json](docs/ovhcloud-api-verification.json).

Useful development commands:

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
```

For security reports, use GitHub private vulnerability reporting when available. Do not post tokens, webhook URLs, or exploitable details in public issues.

### Architecture

- `config`: configuration validation and variable compatibility.
- `ovh`: public catalog and aggregated availability by subsidiary.
- `model`: observations, systems, and filters.
- `state`: persisted state and events.
- `notify`: delivery, backoff, and persistent queues.
- `telegram`: authorized commands and per-chat settings.
- `main`: orchestration, shutdown, and health checks.
