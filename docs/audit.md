# Audit fonctionnel et OVHcloud — 26 décembre 2026

## Dépôts étudiés

Les deux dépôts d'origine sont publics, sans fichier de licence ni licence déclarée dans l'API GitHub, et n'avaient pas de tag au moment de l'audit. Leur historique reste accessible à leur adresse d'origine. Après confirmation du propriétaire du nouveau projet, l'application est développée dans un dépôt privé distinct.

| Projet | Fonctionnalités | Limites observées |
|---|---|---|
| [nashdv/vps-checker](https://github.com/nashdv/vps-checker) | Node.js + dotenv, Discord embed, six modèles, filtre datacenter, polling 30 s | Filiale ASIA fixe, Linux seul, codes de génération fixes, erreurs réseau/JSON assimilées à une absence de stock, états volatils, pas de contrôle du statut d'envoi Discord, Docker Node avec utilisateur par défaut |
| [Kolbeo/ovh-vps-checker-bot](https://github.com/Kolbeo/ovh-vps-checker-bot) | Python, aiohttp, dotenv, python-telegram-bot avec job queue, OS et plan sélectionnables, commandes, démarrage facultatif | Europe uniquement, disponibilité agrégée en booléen par chat et plan, pas de liste d'autorisation, états et réglages volatils, session HTTP créée à chaque vérification |

## Tests réels en lecture seule

Les 25 filiales listées dans le catalogue public ont été interrogées sur les hôtes Europe, Canada et USA via GET `/v1/vps/order/rule/datacenter/aggregated` avec 10 modèles des générations 2025 et 2027. Les réponses et lieux observés figurent dans [ovhcloud-api-verification.json](ovhcloud-api-verification.json).

- 21 filiales ont fourni des modèles et des datacenters (dont USA).
- CZ, FI et LT ont répondu HTTP 200 avec modèle vide. Les vérifications individuelles du modèle VPS-2 2027 ont retourné HTTP 404.
- EU a renvoyé HTTP 500 sur l'endpoint agrégé puis sur l'endpoint individuel.
- Les modèles vps-2025-model1 à vps-2025-model6 étaient annoncés sans stock lors des essais représentatifs FR, CA, ASIA et US. Les modèles vps-2027-model1 à vps-2027-model4 étaient présents ; des disponibilités Windows ont été observées au Canada et aux USA.
- Les modèles 2027 ont des lignes distinctes par stockage (remoteStorage). Les doublons exacts peuvent être éliminés à partir de cette clé.
- Le catalogue public `/v1/order/catalog/public/vps` a répondu sur FR, CA, ASIA et US avec des produits commerciaux et leurs plan codes. Les nouveaux endpoints plan codes et vpsPlans ont répondu sur FR et CA mais ont refusé US (HTTP 400). Le catalogue public est utilisé pour la découverte.
- Le catalogue comprend également des familles historiques VPS Starter, Value, Essential, Comfort, Elite et VLE. Leur présence indique une référence catalogue, sans garantie d'achat ou de stock actuel.
- Une requête agrégée contenant les 41 plans canoniques découverts dans les catalogues FR et US a retourné 41 modèles sur chacune de ces deux filiales (HTTP 200) avec les états available et out-of-stock.
- 13 codes de datacenters distincts ont été observés : 7 en Europe, 3 en Asie/Pacifique, 1 au Canada et 2 aux USA.

Documentation officielle : [API VPS catalogue](https://developers.eu.ovhcloud.com/reference/bare-metal-cloud/vps/catalog/), [API Noms et codes du catalogue](https://developers.eu.ovhcloud.com/reference/product-catalog/), [API VPS produit](https://developers.eu.ovhcloud.com/reference/product-catalog/bare-metal-cloud/vps/).

Les réponses de disponibilité ne prouvent pas la possibilité de commander un VPS. Les filiales en erreur restent explicitement non validées. Aucun achat, webhook ou envoi Telegram réel effectué pendant l'audit.

