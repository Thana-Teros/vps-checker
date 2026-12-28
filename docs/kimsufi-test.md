# VPS et Kimsufi : configuration et stockage de 0.4.0

> Guide historique de la 0.4.0. Depuis la 0.5.0, le Compose principal monte également `vps-checker-dedicated-data:/data-dedicated` pour les autres gammes. Voir le [README actuel](../README.md).

## Installation neuve

Créer un dossier de configuration neuf et compléter les paramètres avant le premier démarrage :

```sh
mkdir -p config
cp .env.example config/.env
nano config/.env
sudo chown -R 65532:65532 config
sudo chmod 700 config
sudo chmod 600 config/.env
docker compose pull
docker compose up -d
docker compose logs -f
```

Le conteneur s’exécute avec l’UID/GID 65532. Le bind mount doit être accessible en écriture pour enregistrer les réglages du bot. Pour modifier ensuite les paramètres, utiliser `sudo nano config/.env`, puis `docker compose up -d`.

Docker Compose 2.24 ou ultérieur est nécessaire. Un ancien `.env` à la racine reste accepté ; `config/.env` prend priorité si les deux existent.

## Trois emplacements de stockage

| Emplacement sur l’hôte | Montage dans le conteneur | Contenu |
| --- | --- | --- |
| `./config` — bind mount | `/config` | `.env`, réglages Telegram, filtres par chat, suivi des commandes et métadonnées communes |
| `vps-checker-state` — volume Docker | `/data` | Observations VPS et alertes VPS en attente |
| `vps-checker-kimsufi-data` — volume Docker | `/data-kimsufi` | Observations Kimsufi et alertes Kimsufi en attente |

Il s’agit d’un seul conteneur avec deux volumes de données et un dossier de configuration partagé. Les chemins sont fixés par le Compose : `BOT_STATE_FILE=/config/bot-state.json`, `STATE_FILE=/data/state.json` et `KIMSUFI_STATE_FILE=/data-kimsufi/state.json`.

## Activer chaque catalogue indépendamment

Définir les deux réglages dans `config/.env` :

| Mode | ENABLE_VPS | ENABLE_KIMSUFI |
| --- | --- | --- |
| VPS uniquement, valeur par défaut | true | false |
| Kimsufi uniquement | false | true |
| Les deux catalogues | true | true |
| Aucune vérification de stock | false | false |

Un catalogue désactivé n’est pas interrogé et ses alertes en attente ne sont pas envoyées. Ses données sont conservées. Avec les deux désactivés, le bot reste démarré pour ses commandes et réglages, sans contrôle de stock.

`WATCHED_MODELS=all` suit tous les modèles découverts des catalogues activés. Pour une sélection, utiliser les codes VPS et les codes Kimsufi préfixés par `kimsufi:`. Les filtres de localité, région et filiale restent applicables. Le filtre Linux/Windows concerne uniquement les VPS.

Les langues sont indépendantes : `DISCORD_LANGUAGE=fr`, `TELEGRAM_LANGUAGE=en`, par exemple. Le premier cycle établit un état de référence silencieux par défaut.

Le fichier facultatif `docker-compose.kimsufi.yml` force seulement `ENABLE_KIMSUFI=true` ; il utilise les mêmes deux volumes et le même bind mount que le Compose principal.

## Sauvegarder la configuration

Le dossier `config` contient aussi les secrets du bot et des webhooks. Sauvegarde privée :

```sh
mkdir -p .local-backups
(umask 077; sudo tar -czf - config > ".local-backups/config-$(date -u +%Y%m%dT%H%M%SZ).tar.gz")
```

Pour une sauvegarde complète, conserver également les deux volumes Docker. Ne pas employer `docker compose down -v` pour garder leurs données.

## Compatibilité avec une installation existante

Pour une installation déjà utilisée, conserver le volume actuellement monté sous `/data`, même s’il porte un autre nom. Ajouter le volume Kimsufi sous `/data-kimsufi` et le bind mount `./config:/config`. Copier les paramètres de l’ancien `.env` vers `config/.env` au lieu de recopier l’exemple.

Au démarrage, les observations et alertes de l’ancien état combiné sont réparties dans les fichiers propres à chaque catalogue. Les réglages communs passent dans le bind mount. Une sauvegarde avant cette transition permet de revenir à la version précédente.

Pour les essais de validation, préférer un nouveau projet Compose avec un dossier de configuration et des volumes neufs. Ne pas réutiliser le même bot Telegram simultanément sur deux instances.

Les liens Kimsufi ouvrent le catalogue officiel avec le code du modèle, sans préremplir le panier.

## English

Version 0.4.0 uses one container with three storage mounts:

- `./config:/config`: bind mount for parameters, shared bot settings and Telegram chat filters.
- `vps-checker-state:/data`: VPS observations and pending alerts.
- `vps-checker-kimsufi-data:/data-kimsufi`: Kimsufi observations and pending alerts.

For a fresh install, create `config`, copy `.env.example` to `config/.env`, and configure at least one notification channel. Give UID/GID 65532 write access to the directory using the commands above, then start with `docker compose pull` and `docker compose up -d`. Docker Compose 2.24 or later is required.

The switches `ENABLE_VPS` and `ENABLE_KIMSUFI` are independent. Use true/false for VPS only, false/true for Kimsufi only, true/true for both, or false/false to pause stock checks while keeping the bot running. Disabled catalogs preserve their data and pending alerts. `WATCHED_MODELS=all` selects all discovered models in enabled catalogs.

Channel languages remain independent. The optional Kimsufi Compose file only forces Kimsufi on; it shares the main storage layout. A legacy root `.env` is supported, with `config/.env` taking precedence.

Back up the config directory privately because it includes tokens and webhook secrets. Back up both Docker volumes for a complete recovery.

Existing installations should preserve the volume mounted at `/data` and add the Kimsufi volume and configuration bind mount. Legacy combined state is migrated to the separate files. Fresh validation tests should use a new Compose project, configuration directory and empty volumes.
