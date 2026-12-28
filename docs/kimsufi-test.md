# Essayer Kimsufi sur un VPS

Préversion : **0.4.0-kimsufi.1**, sur la branche `feature/kimsufi-catalog`.

Le fichier Compose complémentaire utilise l'image de test GHCR, active Kimsufi et remplace le volume monté sous `/data` par un volume dédié. Le volume stable est conservé pour le retour arrière. Les réglages Telegram mémorisés dans le volume stable ne sont pas copiés : utiliser `/watch` dans le chat autorisé, ou définir `TELEGRAM_CHAT_ID`.

Depuis le répertoire du dépôt, conserver le fichier `.env` et sauvegarder les éventuelles modifications locales du Compose avant de changer de branche :

```sh
git fetch origin
git switch --track origin/feature/kimsufi-catalog
docker compose -f docker-compose.yml -f docker-compose.kimsufi.yml pull
docker compose -f docker-compose.yml -f docker-compose.kimsufi.yml up -d
docker compose -f docker-compose.yml -f docker-compose.kimsufi.yml logs -f
```

Si la branche existe déjà localement, utiliser `git switch feature/kimsufi-catalog`, puis `git pull --ff-only`.

Les services ont le même nom et le même projet Compose : cette commande remplace l'instance existante par l'instance de test. Ne pas lancer une seconde instance avec le même bot Telegram.

Dans `.env`, `WATCHED_MODELS=all` permet de suivre les deux catalogues. Une liste de modèles VPS uniquement exclut Kimsufi : ajouter les codes Kimsufi souhaités avec le préfixe `kimsufi:`, ou utiliser `all`. Les filtres de datacenter, région et filiale continuent de s'appliquer.

Les liens Kimsufi mènent au catalogue officiel avec le code du modèle dans l’URL ; ils ne préremplissent pas le panier.

Les langues restent indépendantes : `DISCORD_LANGUAGE=fr`, `TELEGRAM_LANGUAGE=en`, par exemple. Le premier cycle initialise les observations ; les alertes suivantes signalent les changements. Pour recevoir un état disponible initial, définir `NOTIFY_INITIAL=true` avant le premier démarrage sur le nouveau volume.

Retour à l'image stable avec le volume d'origine :

```sh
docker compose -f docker-compose.yml up -d
```

Le Compose principal reste épinglé sur `0.3.1`. Ne pas utiliser `down -v` si les volumes doivent être conservés.

## English

Test prerelease: **0.4.0-kimsufi.1**, branch `feature/kimsufi-catalog`.

The additional Compose file selects the GHCR test image, enables Kimsufi, and mounts a separate state volume. The stable volume stays available for rollback. Persisted Telegram chat settings are not copied: use `/watch` from an authorized chat, or set `TELEGRAM_CHAT_ID`.

Run the commands above from the repository directory after preserving any local Compose edits. Keep your `.env` file. If the branch already exists locally, use `git switch feature/kimsufi-catalog` and `git pull --ff-only`.

The Compose project and service names stay the same, so the test replaces the running instance. Do not run a second instance with the same Telegram bot.

Set `WATCHED_MODELS=all` to watch both catalogs, or add exact Kimsufi model codes prefixed with `kimsufi:` to your existing list. Datacenter, region and subsidiary filters still apply. Channel languages remain independent.

Kimsufi links open the official catalog with the model code in the URL; they do not prefill a cart.

The first cycle records the baseline. Set `NOTIFY_INITIAL=true` before the first start on the new volume if you want initial availability alerts.

To roll back to stable with the original volume, run `docker compose -f docker-compose.yml up -d`. The main Compose file still pins `0.3.1`. Keep the volumes by avoiding `down -v`.

