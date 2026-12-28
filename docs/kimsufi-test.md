# Kimsufi : déploiement et migration vers 0.4.0

La version stable **0.4.0** intègre les catalogues VPS et Kimsufi. L’image publique est `ghcr.io/thana-teros/vps-checker:0.4.0`.

## Installation ou mise à jour standard

Conserver le fichier `.env` contenant les secrets et les réglages existants. Dans le Compose utilisé sur le serveur, remplacer uniquement le tag de l’image par `0.4.0`, puis lancer :

```sh
docker compose pull
docker compose up -d
docker compose logs -f
```

Le fichier `.env.example` fournit les paramètres de référence ; ne pas le recopier sur un `.env` déjà configuré.

Activer Kimsufi dans `.env` :

```dotenv
ENABLE_KIMSUFI=true
WATCHED_MODELS=all
```

`WATCHED_MODELS=all` inclut les deux catalogues. Pour une sélection, conserver les codes VPS voulus et ajouter les codes exacts Kimsufi préfixés par `kimsufi:`. La commande Telegram `/models` accepte la même syntaxe. Les filtres de datacenter, région et filiale s’appliquent aux deux catalogues. Le filtre Linux/Windows concerne les VPS uniquement.

Les langues restent indépendantes : `DISCORD_LANGUAGE=fr` et `TELEGRAM_LANGUAGE=en`, par exemple. Le premier cycle initialise les nouvelles observations ; les alertes signalent ensuite les changements.

## Depuis la VM de test Kimsufi

Si la VM utilise déjà `0.4.0-kimsufi.1`, remplacer le tag de son image par `0.4.0` et conserver son montage de volume. Les réglages et observations restent ainsi disponibles.

Si le déploiement utilise le fichier complémentaire `docker-compose.kimsufi.yml`, continuer à l’utiliser :

```sh
docker compose -f docker-compose.yml -f docker-compose.kimsufi.yml pull
docker compose -f docker-compose.yml -f docker-compose.kimsufi.yml up -d
docker compose -f docker-compose.yml -f docker-compose.kimsufi.yml logs -f
```

Le fichier complémentaire utilise désormais l’image stable 0.4.0, active Kimsufi et conserve le volume `vps-checker-kimsufi-state`. Le Compose principal conserve son propre volume `vps-checker-state`. Passer d’un fichier à l’autre sélectionne donc un état différent.

Un nouveau volume ne contient pas les réglages Telegram d’un autre volume. Utiliser `/watch` depuis un chat autorisé, ou définir `TELEGRAM_CHAT_ID`. Ne pas utiliser le même bot Telegram sur deux instances simultanées.

## Liens et retour arrière

Les liens Kimsufi ouvrent le catalogue officiel avec le code du modèle dans l’URL ; ils ne préremplissent pas de panier.

Avant une mise à jour, sauvegarder le volume employé. Pour revenir à la préversion testée ou à 0.3.1, remettre son tag d’image et conserver le montage du volume approprié ; restaurer la sauvegarde si nécessaire. Les tags et digests précédents sont consignés dans [VERSIONS.md](../VERSIONS.md). Ne pas utiliser `down -v` pour conserver les volumes.

## English

Stable version **0.4.0** includes VPS and Kimsufi catalogs. Public image: `ghcr.io/thana-teros/vps-checker:0.4.0`.

Keep the existing `.env` and volume mount. Change the image tag to `0.4.0`, then run `docker compose pull` and `docker compose up -d`. Use `.env.example` as a reference without overwriting configured secrets.

Set `ENABLE_KIMSUFI=true` to enable Kimsufi and `WATCHED_MODELS=all` to monitor both catalogs. Exact Kimsufi model codes use the prefix `kimsufi:`; Telegram `/models` accepts the same syntax. Location, region and subsidiary filters apply to both catalogs. Operating system filters apply only to VPS.

Keep the same Compose files when upgrading the test VM. The optional `docker-compose.kimsufi.yml` now selects stable 0.4.0 and retains the separate `vps-checker-kimsufi-state` volume. The main Compose file uses `vps-checker-state`. Switching files selects a different state volume.

Channel languages remain independent. A new volume starts without another volume’s Telegram settings: use `/watch` from an allowed chat, or configure `TELEGRAM_CHAT_ID`. Run one instance per Telegram bot.

Kimsufi links open the official catalog with the model code and do not prefill a cart. Back up the active volume before upgrading. To roll back, restore a previous image tag and the appropriate volume backup when needed. Previous digests are recorded in [VERSIONS.md](../VERSIONS.md). Avoid `down -v` to preserve volumes.
