# VPS Checker

Application Rust autonome de surveillance des disponibilités OVHcloud, avec Discord et Telegram facultatifs. Elle n'utilise aucun identifiant OVHcloud et ne passe aucune commande.

Ce projet original a été conçu après analyse fonctionnelle de [nashdv/vps-checker](https://github.com/nashdv/vps-checker) et [Kolbeo/ovh-vps-checker-bot](https://github.com/Kolbeo/ovh-vps-checker-bot). Les deux dépôts étant sans licence de redistribution identifiée, aucun code de leurs implémentations n'est incorporé. Leurs auteurs sont crédités pour leurs projets et idées fonctionnelles.

## Déploiement

Version actuelle : **0.3.1**. Le [package GHCR privé](https://github.com/Thana-Teros/vps-checker/pkgs/container/vps-checker) contient les images testées pour Linux amd64 et arm64. Les digests et résultats sont consignés dans [VERSIONS.md](VERSIONS.md).

1. Créer un token d'accès GitHub disposant de `read:packages` et se connecter à GHCR (package privé).
2. Copier `.env.example` vers `.env` puis configurer Discord, Telegram, ou les deux.
3. Démarrer avec Docker Compose.

```sh
docker login ghcr.io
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

Éditer le tag explicite de l'image dans le Compose et utiliser `docker compose pull && docker compose up -d`. Conserver une sauvegarde du volume avant changement de version. Pour revenir en arrière, remettre l'ancien tag ou le digest enregistré dans VERSIONS.md et restaurer le volume correspondant si le format d'état a changé. Le package GHCR reste privé.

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

