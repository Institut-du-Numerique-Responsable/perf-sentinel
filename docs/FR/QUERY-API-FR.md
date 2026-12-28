# API de requêtage du daemon

Le daemon Perf Sentinel expose une API HTTP de requêtage qui permet à des
systèmes externes de récupérer les findings, les explications de traces,
les corrélations cross-trace et la liveness du daemon. Utilisez-la pour
alimenter des alertes Prometheus, des dashboards Grafana, des runbooks
on-call ou des scripts de gate CI personnalisés sans parser les logs
NDJSON.

L'API a été livrée en v0.4.0 et a un contrat de stabilité.

## Sommaire

- [Vue d'ensemble des endpoints](#vue-densemble-des-endpoints) : description en une ligne par endpoint.
- [Porte de lecture](#porte-de-lecture) : `[daemon] require_read_key` met chaque lecture derrière une clé.
- [Restreindre les écritures en production](#restreindre-les-écritures-en-production-reverse-proxy) : réserver les acks et l'export de rapport à un groupe via un reverse proxy.
- [Endpoints](#endpoints) : référence complète par endpoint avec requête, réponse et exemples concrets.
- [Réponses d'erreur](#réponses-derreur) : codes de statut et formes du corps.
- [Cas d'usage](#cas-dusage) : alerting Prometheus, panneaux Grafana personnalisés, runbooks SRE.
- [Contrat de stabilité](#contrat-de-stabilité) : garanties de stabilité v0.4.1+.
- [Voir aussi](#voir-aussi) : références croisées vers les docs reliées.

## Vue d'ensemble des endpoints

| Méthode | Chemin                          | Rôle                                                                                       |
|---------|---------------------------------|--------------------------------------------------------------------------------------------|
| GET     | `/api/status`                   | Liveness du daemon, version, uptime, compteurs en cours                                    |
| GET     | `/api/config`                   | Configuration `[daemon]` effective, lecture seule, secrets résumés (depuis 0.8.8)          |
| GET     | `/api/energy`                   | Santé live des backends énergie/intensité (depuis 0.8.8)                                   |
| GET     | `/api/findings`                 | Findings récents depuis le ring buffer, avec filtres service, type et severity             |
| GET     | `/api/findings/{trace_id}`      | Tous les findings d'une trace                                                              |
| GET     | `/api/explain/{trace_id}`       | Arbre de spans d'une trace encore en mémoire daemon, findings annotés en ligne             |
| GET     | `/api/correlations`             | Corrélations temporelles cross-trace actives                                               |
| GET     | `/api/export/report`            | Snapshot de l'état live en JSON Report, pipe-compatible avec `report --input -`            |
| POST    | `/api/findings/{signature}/ack` | Acquitter un finding au runtime (depuis 0.5.20)                                            |
| DELETE  | `/api/findings/{signature}/ack` | Révoquer un ack runtime                                                                    |
| GET     | `/api/acks`                     | Lister les acks runtime actifs                                                             |
| POST    | `/api/incidents`                | Enregistrer un incident depuis un webhook Alertmanager et figer sa fenêtre (depuis 0.20.0) |
| GET     | `/api/incidents`                | Lister les incidents enregistrés avec leurs findings figés (depuis 0.20.0)                 |
| GET     | `/api/detections`               | Détections par jour UTC et par signature, paginées par curseur (depuis 0.37.0)             |

Tous les endpoints retournent du `application/json`. Pas de couche
d'identité, seulement trois secrets partagés optionnels. `[daemon.ack]
api_key` et `[daemon.incidents] api_key` gardent leurs écritures et le
`GET` qui les accompagne. `[daemon] read_api_key` ouvre ces deux `GET`
sans le pouvoir d'écrire, donc un dashboard ne détient jamais une clé
capable d'acquitter ou de fabriquer un incident. Le Hub lit lui aussi
avec cette clé. Seul un Hub configuré pour relayer les acks (Hub 0.3.0
et suivants, une clé d'ack par source) détient en plus `[daemon.ack]
api_key` pour ce daemon, et ne l'envoie que sur ces écritures.
`[daemon] require_read_key = true` met aussi chaque autre `GET` derrière
ces clés, voir [Porte de lecture](#porte-de-lecture). Le daemon
écoute sur `127.0.0.1` par défaut
(voir `[daemon] listen_address` dans `docs/FR/CONFIGURATION-FR.md`), donc
l'API n'est joignable que depuis l'hôte qui exécute le daemon, sauf si
vous élargissez explicitement l'adresse d'écoute. Élargir vers une adresse
non-loopback journalise un avertissement au démarrage (les endpoints n'ont pas
d'auth applicative, le daemon attend donc un reverse-proxy ou une network
policy en frontal, le modèle Kubernetes où le pod écoute sur `0.0.0.0`
derrière un Service et une NetworkPolicy). Pour laisser les devs
lire les findings tout en réservant les écritures (acks) et l'export du
rapport officiel aux architectes ou au DevOps, voir
[Restreindre les écritures en production](#restreindre-les-écritures-en-production-reverse-proxy).

### Notes de déploiement

- L'API de requêtage partage le même port HTTP que l'ingestion OTLP HTTP
  (`[daemon] listen_port_http`, défaut `4318`), l'endpoint Prometheus
  `/metrics` et la sonde de liveness `GET /health`.
- L'API de requêtage peut être désactivée au démarrage avec
  `[daemon] api_enabled = false`. Utile quand le daemon tourne dans un
  hôte multi-tenant hostile et que vous ne voulez que l'ingestion OTLP.
  Dans ce mode, `/metrics` et `/health` restent exposés : ce sont des
  surfaces d'infrastructure, pas partie de l'API de requêtage.
- Pour les sondes Kubernetes ou load-balancer, préférer `GET /health` à
  `GET /api/status` : `/health` est toujours actif, ne prend aucun verrou
  et reste réactif sous toute charge d'ingestion.
- Le port HTTP sert au plus 512 connexions à la fois, en clair ou en
  TLS, et ferme aussitôt une connexion au-delà. Une connexion sans
  requête en cours pendant 15 s (avant sa première requête ou entre deux)
  est fermée, et toute connexion est fermée au bout de 2 minutes (après
  sa requête en cours, avec 10 s de grâce). Les exporteurs se
  reconnectent d'eux-mêmes.
- `/api/findings`, `/api/detections`, `/api/correlations` et
  `/api/export/report` partagent un pool de 8 réponses en cours. Une
  réponse compte tant que le client n'a pas lu son corps, et un
  neuvième appelant reçoit `503` jusqu'à ce que l'une d'elles se
  termine. Un corps encore non lu au bout de 30 s est coupé et sa
  connexion fermée.
- Sur une adresse de loopback, le port HTTP ne répond qu'aux noms
  `Host` qu'il connaît, contre le DNS rebinding : `localhost`, les IP
  littérales et `[daemon] allowed_hosts`. Tout autre nom reçoit `421`.
  Sur une autre adresse, la vérification s'applique une fois
  `allowed_hosts` renseigné. Voir [CONFIGURATION-FR.md](CONFIGURATION-FR.md).
- La taille du **ring buffer** (un buffer circulaire à taille fixe qui
  évince les plus anciennes entrées une fois plein) des findings est bornée par
  `[daemon] max_retained_findings` (défaut `10000`). Les findings plus
  anciens sont évincés en FIFO.

## Porte de lecture

Par défaut les lectures sont ouvertes à quiconque atteint le port, sauf
`GET /api/acks` et `GET /api/incidents`, qui suivent leur clé d'écriture,
et `[daemon] read_api_key` n'ajoute jamais de porte. `[daemon]
require_read_key = true` met chaque `GET` (et `HEAD`) de l'API de requête
derrière une clé. Désactivé, rien ne change sur cette page.

| Route                                                                                                                                                                      | Clés acceptées                                                                   |
|----------------------------------------------------------------------------------------------------------------------------------------------------------------------------|----------------------------------------------------------------------------------|
| `GET /api/findings`, `/api/findings/{trace_id}`, `/api/explain/{trace_id}`, `/api/correlations`, `/api/export/report`, `/api/acks`, `/api/status`, `/api/config`, `/api/energy`, `/api/detections` | `[daemon] read_api_key` ou `[daemon.ack] api_key`                                |
| `GET /api/incidents`                                                                                                                                                       | `[daemon] read_api_key` ou `[daemon.incidents] api_key`, jamais la clé d'ack     |
| `POST` et `DELETE`                                                                                                                                                         | inchangés : leur propre clé d'écriture, jamais la clé de lecture                 |

- Chaque route accepte ce que son handler accepte, donc aucune clé ne
  franchit la porte pour être refusée derrière.
- La clé passe en `X-API-Key` ou en `Authorization: Bearer <clé>`.
- Une clé que le daemon n'a pas configurée n'ouvre rien.
- Une lecture refusée répond `401` avec `{"error": "missing or invalid X-API-Key or Authorization: Bearer"}`,
  et seul un `GET /api/incidents` refusé est compté, dans
  `perf_sentinel_incidents_rejected_total{reason="unauthorized"}`, comme son
  handler le compte déjà.
- Un chemin inconnu reste en `404`, et la couche CORS répond aux requêtes
  preflight avant la porte.
- `/metrics`, `/health`, l'ingestion OTLP et la socket JSON ne font pas
  partie de l'API de requête et restent ouverts.
- L'interrupteur exige `read_api_key` (ou `PERF_SENTINEL_READ_API_KEY`), et
  refuse `[daemon.cors] allowed_origins = ["*"]`.

```bash
curl -H "X-API-Key: $PERF_SENTINEL_READ_API_KEY" "http://localhost:4318/api/findings?limit=10"
curl -H "Authorization: Bearer $PERF_SENTINEL_READ_API_KEY" http://localhost:4318/api/status
curl -s -H "X-API-Key: $PERF_SENTINEL_READ_API_KEY" http://localhost:4318/api/export/report \
    | perf-sentinel report --input - --output report.html
```

Une fois l'interrupteur actif, chaque lecteur a besoin de la clé :

- **PerfSentinelHub.** La source porte `AuthHeaderName=X-API-Key` et
  `AuthHeaderValue=<read_api_key>`. Sans elles le poll reçoit `401` et la
  source apparaît injoignable, et les acks et la lecture des incidents
  affichent `unauthorized`.
- **Les datasources Grafana** sur le daemon.
  `examples/grafana-infinity-datasource.yaml` envoie déjà la clé de lecture
  sur chaque requête.
- **`perf-sentinel query`**, chaque sous-commande, `monitor` et `inspect`
  compris : `--api-key-file <PATH>` ou `PERF_SENTINEL_DAEMON_API_KEY`.
- **`curl …/api/export/report | perf-sentinel report`** et tout script sur
  l'API.
- **Le rapport HTML live** (`report --daemon-url`), qui demande la clé une
  fois par onglet, voir [HTML-REPORT-FR.md](HTML-REPORT-FR.md).
- **Le plugin JetBrains.** N'activez pas l'interrupteur sur un daemon que
  lisent les IDE des développeurs tant que le plugin qui y est installé
  n'envoie pas de secret par endpoint (`Authorization: Bearer`). Les
  versions antérieures n'en envoient aucun, et chaque rafraîchissement
  reçoit `401`.

## Restreindre les écritures en production (reverse proxy)

Un besoin de production fréquent est de laisser n'importe quel dev
lire les findings tout en réservant les chemins d'écriture
(acquitter et révoquer) ainsi que l'export du rapport officiel aux
architectes ou au DevOps. Cela empêche qu'un finding soit acquitté sans
l'aval des personnes responsables de la posture de production.

Le daemon ne porte ni fournisseur d'identité ni modèle de rôles. La clé
optionnelle `[daemon.ack] api_key` (voir
[POST /api/findings/{signature}/ack](#post-apifindingssignatureack)) est
un secret unique partagé : elle garde les écritures grossièrement, mais
ne distingue pas un utilisateur d'un autre et ne sait pas exprimer "ce
groupe peut, cet autre non". Pour une autorisation par identité, placez
un reverse proxy devant le daemon. Le proxy authentifie chaque appelant
contre votre SSO, puis autorise selon la méthode HTTP et le chemin. Le
daemon reste un pur moteur d'analyse, ce qui colle à son design (pas de
surface réseau implicite, pas d'IAM embarqué).

La règle appliquée par le proxy :

| Chemin                                                                                                  | GET                          | POST / DELETE                |
|---------------------------------------------------------------------------------------------------------|------------------------------|------------------------------|
| `/api/findings`, `/api/explain/...`, `/api/correlations`, `/api/status`, `/api/config`, `/api/energy`, `/api/detections` | tout utilisateur authentifié | sans objet                   |
| `/api/acks`                                                                                             | groupe privilégié uniquement | sans objet                   |
| `/api/incidents`                                                                                        | groupe privilégié uniquement | groupe privilégié uniquement |
| `/api/findings/{signature}/ack`                                                                         | sans objet                   | groupe privilégié uniquement |
| `/api/export/report`                                                                                    | groupe privilégié uniquement | sans objet                   |

`/api/export/report` est dans la colonne privilégiée parce qu'il
matérialise le snapshot Report complet qui alimente le dashboard HTML
officiel. Produire un rapport officiel est en soi une action
privilégiée, voir [`docs/FR/REPORTING-FR.md`](./REPORTING-FR.md#restreindre-qui-peut-publier-un-rapport-officiel)
pour le pendant côté CI (qui peut lancer `disclose --intent official`).

`/api/acks` y figure car il expose la piste d'audit des acks (identités
des relecteurs, raisons, signatures de findings). Il est aussi protégé
par le daemon lui-même quand `[daemon.ack] api_key` est défini, donc un
proxy en amont doit transmettre un `X-API-Key` pour les utilisateurs
authentifiés, la clé d'ack ou `[daemon] read_api_key`, sinon le daemon
renvoie 401.

### oauth2-proxy + nginx

[oauth2-proxy](https://oauth2-proxy.github.io/oauth2-proxy/) gère
l'authentification OIDC et expose l'identité authentifiée sous forme
d'en-têtes de réponse. Son endpoint `/oauth2/auth` impose aussi
l'appartenance à un groupe par requête via le paramètre de requête
`allowed_groups`, donc la décision d'autorisation est prise par
oauth2-proxy, pas par une logique `if` nginx fragile. nginx route les
chemins privilégiés vers une sous-requête d'auth contrôlée par groupe et
tout le reste vers une sous-requête simple.

`oauth2-proxy.cfg` (mode auth-only, c'est nginx qui proxifie) :

```ini
provider          = "oidc"
oidc_issuer_url   = "https://sso.example.com/realms/prod"
client_id         = "perf-sentinel"
client_secret     = "${OAUTH2_PROXY_CLIENT_SECRET}"   # depuis votre gestionnaire de secrets, jamais commité
cookie_secret     = "${OAUTH2_PROXY_COOKIE_SECRET}"   # base64 sur 32 octets
email_domains     = ["example.com"]
upstreams         = ["static://202"]   # auth-only : retourne 202 au succès, nginx proxifie le daemon
reverse_proxy     = true
set_xauthrequest  = true               # émet X-Auth-Request-User / -Email / -Groups
oidc_groups_claim = "groups"           # pour que le claim de groupe arrive jusqu'à nginx
scope             = "openid email groups"
```

`nginx.conf` (bloc server pertinent) :

```nginx
upstream perf_sentinel { server 127.0.0.1:4318; }   # daemon, loopback-only
upstream oauth2_proxy  { server 127.0.0.1:4180; }

server {
    listen 443 ssl;
    server_name perf-sentinel.internal;
    # ssl_certificate / ssl_certificate_key ...

    # Routes de sign-in et de callback d'oauth2-proxy.
    location /oauth2/ {
        proxy_pass        http://oauth2_proxy;
        proxy_set_header  Host                     $host;
        proxy_set_header  X-Real-IP                $remote_addr;
        proxy_set_header  X-Forwarded-Proto        $scheme;
        proxy_set_header  X-Auth-Request-Redirect  $request_uri;
    }

    # Authentification simple : toute session SSO valide.
    location = /oauth2/auth {
        internal;
        proxy_pass               http://oauth2_proxy;
        proxy_pass_request_body  off;
        proxy_set_header         Content-Length "";
        proxy_set_header         X-Original-URI $request_uri;
    }

    # Authentification contrôlée par groupe : oauth2-proxy retourne 403
    # quand l'appelant n'est pas dans le groupe, ce qu'auth_request
    # propage en 403.
    location = /oauth2/auth-admin {
        internal;
        proxy_pass               http://oauth2_proxy/oauth2/auth?allowed_groups=perf-sentinel-admins;
        proxy_pass_request_body  off;
        proxy_set_header         Content-Length "";
        proxy_set_header         X-Original-URI $request_uri;
    }

    # Routes privilégiées : créer/révoquer un ack et l'export du rapport
    # officiel. Une location regex l'emporte sur le préfixe /api/, donc
    # elles ne retombent jamais sur la règle ouverte ci-dessous.
    location ~ ^/api/(findings/[^/]+/ack|export/report)$ {
        auth_request /oauth2/auth-admin;
        error_page 401 = /oauth2/sign_in;
        auth_request_set $auth_user $upstream_http_x_auth_request_user;
        proxy_set_header X-User-Id $auth_user;   # écrase toute valeur fournie par le client
        proxy_pass       http://perf_sentinel;
        proxy_set_header Host $host;
    }

    # Tout le reste sous /api/ : lecture pour tout utilisateur authentifié.
    location /api/ {
        auth_request /oauth2/auth;
        error_page 401 = /oauth2/sign_in;
        auth_request_set $auth_user $upstream_http_x_auth_request_user;
        proxy_set_header X-User-Id $auth_user;
        proxy_pass       http://perf_sentinel;
        proxy_set_header Host $host;
    }
}
```

### Pourquoi c'est sûr

- **Faites écouter le daemon en loopback**
  (`[daemon] listen_address = "127.0.0.1"`) ou sur une interface interne
  que seul le proxy atteint. Le proxy est la seule porte d'entrée.
- **Gardez `[daemon.ack] api_key` défini** comme second facteur. Si
  quelqu'un atteint le port du daemon en direct, en contournant le proxy,
  il ne peut toujours pas écrire sans la clé.
- **Donnez aux dashboards et au Hub `[daemon] read_api_key`**, jamais une
  clé d'écriture. Une fuite de leur configuration permet alors de lister
  les acks et les incidents, pas d'acquitter un finding ni de fabriquer un
  incident.
- **Le daemon fait confiance à `X-User-Id`** pour le champ d'audit `by`.
  Il est auto-déclaré, ce n'est pas un principal authentifié : sans proxy,
  n'importe quel appelant peut lui donner la valeur de son choix, traitez
  donc `by` comme une étiquette indicative, pas comme un enregistrement
  non-répudiable. Le bloc nginx le pose depuis la sous-requête
  authentifiée (`$auth_user`) et écrase donc toute valeur fournie par le
  client, ce qui ferme la faille d'usurpation. L'identité authentifiée
  atterrit alors dans le store JSONL d'acks, vous donnant une piste
  d'audit de qui a acquitté quoi.
- `perf-sentinel-admins` est illustratif. Utilisez le groupe que votre
  IdP expose dans le claim `groups`.

## Endpoints

### GET /api/status

Retourne un objet de liveness compact. Utilisez-le comme readiness probe
ou comme moyen le moins coûteux de vérifier que le daemon tourne.

**Paramètres de requête :** aucun.

**Forme de la réponse :**

| Champ                     | Type   | Description                                                                                    |
|---------------------------|--------|------------------------------------------------------------------------------------------------|
| `version`                 | string | Version du binaire daemon (version du package Cargo)                                           |
| `uptime_seconds`          | number | Secondes depuis le démarrage du processus daemon                                               |
| `active_traces`           | number | Traces actuellement présentes dans la fenêtre de corrélation                                   |
| `max_active_traces`       | number | Plafond configuré de la fenêtre de corrélation (depuis 0.8.8)                                  |
| `analysis_queue_depth`    | number | Batches en attente dans la file du worker d'analyse (depuis 0.8.8)                             |
| `analysis_queue_capacity` | number | Plafond configuré de cette file (depuis 0.8.8)                                                 |
| `stored_findings`         | number | Findings actuellement retenus dans le ring buffer de requêtage                                 |
| `max_retained_findings`   | number | Plafond configuré de ce ring buffer (depuis 0.8.8)                                             |
| `oldest_finding_ms`       | number | Instant de détection du plus ancien finding retenu, absent si le ring est vide (depuis 0.20.0) |
| `findings_stored_total`   | number | Findings entrés dans le ring depuis le démarrage du daemon, évincés compris, remis à zéro par un redémarrage (depuis 0.31.2) |
| `disclosure_archive`      | object | Jours détenus en cumuls quotidiens, `{ oldest_day, days, last_closed_day }` (depuis 0.28.0)    |
| `detection_ledger`        | object | Horizon du registre de détections, `{ ledger_id, started_ms, retained_days, oldest_day, current_day, sealed_through }` (depuis 0.37.0) |

Les trois paires gauge/plafond alimentent le graphe Headroom de
l'onglet Trends de `perf-sentinel query monitor` : chaque paire se lit
comme "à quel point cette gauge runtime approche de son plafond
configuré". Le conseiller de réglages commence à émettre des indications
à 90 % de `max_active_traces`. Les champs sont additifs, donc les
clients écrits contre des daemons plus anciens continuent de parser.

`disclosure_archive` décrit les cumuls quotidiens que `[daemon.archive]`
écrit pour `perf-sentinel disclose`. `oldest_day` et `last_closed_day`
sont des dates UTC, et `days` compte les jours distincts détenus. Une
période qui commence avant `oldest_day` remonte au-delà des cumuls, et
`disclose --intent official` la refuse, sauf si les lignes de fenêtre
qu'il lit remontent aussi loin. Le champ est absent sans
`[daemon.archive]` et tant qu'aucun jour n'est encore clos. `/metrics`
porte les trois mêmes valeurs sous
`perf_sentinel_archive_oldest_day_timestamp_seconds`,
`perf_sentinel_archive_rollup_days` et
`perf_sentinel_archive_last_closed_day_timestamp_seconds`. Voir
[REPORTING-FR.md](REPORTING-FR.md#les-cumuls-quotidiens-tiennent-une-période-0280).

`detection_ledger` porte les mêmes champs que la tête d'une page de
[`GET /api/detections`](#get-apidetections), plus `retained_days`. Les
jours sont des jours epoch UTC, et `sealed_through` vaut `null` tant
qu'aucun jour n'est scellé. L'objet est absent avec
`[daemon.detections] enabled = false`.

**Exemple :**

```bash
curl -sS http://127.0.0.1:4318/api/status
```

```json
{
  "version": "0.8.8",
  "uptime_seconds": 48,
  "active_traces": 12,
  "max_active_traces": 10000,
  "analysis_queue_depth": 0,
  "analysis_queue_capacity": 1024,
  "stored_findings": 5,
  "max_retained_findings": 10000,
  "oldest_finding_ms": 1757000400000,
  "findings_stored_total": 5,
  "disclosure_archive": {
    "oldest_day": "2025-07-01",
    "days": 65,
    "last_closed_day": "2025-09-03"
  },
  "detection_ledger": {
    "ledger_id": "6f1c2a9e-3b4d-4e8f-9a7b-1c2d3e4f5a6b",
    "started_ms": 1793092440000,
    "retained_days": 8,
    "oldest_day": 20753,
    "current_day": 20754,
    "sealed_through": 20753
  }
}
```

### GET /api/config

La configuration `[daemon]` effective du daemon, en lecture seule
(depuis 0.8.8). Alimente l'onglet Config de `perf-sentinel query
monitor`. Construite en liste blanche explicite, jamais une
sérialisation brute de la config interne, donc aucun secret n'est
exposé : les chemins de cert/clé TLS et les clés d'API sont résumés
en booléens (`tls_configured`, `ack_api_key_set`, `read_api_key_set`) et
jamais renvoyés. Les valeurs sont figées au démarrage du daemon.

**Paramètres de requête :** aucun.

**Forme de réponse :** un objet avec les scalaires `[daemon]`
(`listen_addr`, `listen_port`, `listen_port_grpc`, `json_socket`,
`max_active_traces`, `trace_ttl_ms`, `sampling_rate`,
`max_events_per_trace`, `max_payload_size`, `environment`,
`max_retained_findings`, `max_export_findings`,
`max_retained_traces`, `memory_high_water_pct`, `ingest_queue_capacity`,
`analysis_queue_capacity`, `per_service_labels`, `per_grouping_labels`, `findings_stdout`, `api_enabled`), les sous-systèmes résumés
(`tls_configured`, `ack_enabled`, `ack_api_key_set`, `read_api_key_set`,
`incidents_enabled`, `hub_export_enabled`, `cors_allowed_origins`, `archive_configured`) et le bloc de corrélation
(`correlation_enabled`, `correlation_window_ms`,
`correlation_lag_threshold_ms`, `correlation_min_co_occurrences`,
`correlation_min_confidence`, `correlation_fdr_alpha`, `correlation_fdr_method`,
`correlation_max_tracked_pairs`). Les deux champs `correlation_fdr_*` sont absents d'un
daemon antérieur à 0.52.0.

**Exemple :**

```bash
curl -sS http://127.0.0.1:4318/api/config
```

```json
{
  "listen_addr": "127.0.0.1",
  "listen_port": 4318,
  "max_active_traces": 10000,
  "trace_ttl_ms": 30000,
  "sampling_rate": 1.0,
  "environment": "staging",
  "api_enabled": true,
  "tls_configured": false,
  "ack_enabled": true,
  "ack_api_key_set": false,
  "read_api_key_set": false,
  "incidents_enabled": false,
  "hub_export_enabled": false,
  "cors_allowed_origins": [],
  "archive_configured": false,
  "correlation_enabled": false,
  "correlation_max_tracked_pairs": 10000
}
```

(Champs omis ci-dessus par souci de concision. La réponse live porte
l'ensemble complet listé sous **Forme de réponse**.)

### GET /api/energy

Santé live des seize backends énergie/intensité (depuis 0.8.8) : les
cinq sources d'énergie scrappées (Alumet, Scaphandre, Kepler,
Redfish, SPECpower cloud), les deux requêtes CPU d'hôte (`database_cpu`,
`broker_cpu`) et les neuf API d'intensité temps réel,
Electricity Maps et les flux des gestionnaires de réseau (RTE éCO2mix,
NESO, Fingrid, Energinet, REE e·sios, Open Electricity, MAVIR, em6). Alimente l'onglet Scrapers de `perf-sentinel query monitor`. Le
mix effectif lui-même (quelle source a gagné la chaîne de précédence
par service, intensité de grille par région) vit sur
`/api/export/report` sous `green_summary`. Cet endpoint répond
seulement "chaque backend est-il configuré, frais, et en succès".

**Paramètres de requête :** aucun.

**Forme de réponse :** un objet avec un tableau `backends` de seize
entrées dans un ordre fixe suivant la chaîne de précédence de l'énergie
mesurée (`alumet`, `scaphandre`, `kepler`, `redfish`, `cloud_energy`,
`database_cpu`, `broker_cpu`, `electricity_maps`, `rte_eco2mix`, `neso`, `fingrid`, `energinet`, `ree_esios`,
`open_electricity`, `mavir`, `em6`), chacune :

| Champ                     | Type    | Description                                                                                                                                                                                      |
|---------------------------|---------|--------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| `backend`                 | string  | Nom stable du backend                                                                                                                                                                            |
| `configured`              | boolean | Si le backend est configuré, d'après la config `[green]` figée au démarrage du daemon                                                                                                            |
| `last_scrape_age_seconds` | number  | Secondes depuis le dernier scrape réussi, à la date du dernier tick du scraper (mêmes sémantiques que la gauge `/metrics`). Omis si non configuré ou si le backend n'a pas de gauge de fraîcheur |
| `scrapes_ok`              | number  | Scrapes réussis depuis le démarrage. Omis si non configuré ou non scrappé (`cloud_energy`, `database_cpu`, `broker_cpu`, `electricity_maps`, flux réseau)                                         |
| `scrapes_failed`          | number  | Scrapes échoués depuis le démarrage. Mêmes règles d'omission que `scrapes_ok`                                                                                                                    |

Les champs optionnels sont omis plutôt que mis à zéro pour les backends
non configurés : les gauges Prometheus sous-jacentes sont
pré-enregistrées à 0, et un `0` littéral se lirait comme un scrape
frais. `electricity_maps` et les flux des gestionnaires de réseau n'ont
pas de gauge de fraîcheur. Leur vivacité se lit dans les entrées `intensity_source = "real_time"` de la ventilation
par région du rapport.

`database_cpu` et `broker_cpu` sont les requêtes CPU des hôtes de
`[green.database_static]` et `[green.broker_static]`. Chacune est
configurée quand sa section renseigne `cpu_query`, et son âge est la
gauge `perf_sentinel_database_cpu_last_scrape_age_seconds` ou
`perf_sentinel_broker_cpu_last_scrape_age_seconds`.

Deux précautions de lecture sur l'âge. Un backend configuré lit encore
`last_scrape_age_seconds = 0.0` pendant son premier intervalle de
scrape après le démarrage du daemon, avant le moindre scrape : le lire
avec `scrapes_ok = 0` pour distinguer "pas encore scrappé" de "frais".
Et pour `cloud_energy`, l'âge suit la joignabilité de
l'endpoint Prometheus configuré, pas la couverture par service : un
tick compte comme réussi dès qu'un service produit une lecture.

**Exemple :**

```bash
curl -sS http://127.0.0.1:4318/api/energy
```

```json
{
  "backends": [
    { "backend": "alumet", "configured": false },
    {
      "backend": "scaphandre",
      "configured": true,
      "last_scrape_age_seconds": 3.0,
      "scrapes_ok": 120,
      "scrapes_failed": 2
    },
    { "backend": "kepler", "configured": false },
    { "backend": "redfish", "configured": false },
    { "backend": "cloud_energy", "configured": false },
    { "backend": "database_cpu", "configured": false },
    { "backend": "broker_cpu", "configured": false },
    { "backend": "electricity_maps", "configured": true },
    { "backend": "rte_eco2mix", "configured": false },
    { "backend": "neso", "configured": false },
    { "backend": "fingrid", "configured": false },
    { "backend": "energinet", "configured": false },
    { "backend": "ree_esios", "configured": false },
    { "backend": "open_electricity", "configured": false },
    { "backend": "mavir", "configured": false },
    { "backend": "em6", "configured": false }
  ]
}
```

### GET /api/findings

Retourne un tableau JSON des findings récents, du plus récent au plus
ancien. Chaque élément encapsule le finding lui-même plus des métadonnées
d'occurrence côté daemon. La détection est par trace, un pattern
récurrent est donc détecté une fois par trace qui le présente. Le buffer
conserve ces instances, et ce listing les replie par signature canonique
(la même clé que les acquittements) pour qu'un problème distinct tienne
en une ligne (depuis 0.10.0). Le repli a lieu à la lecture :
`/api/findings/{trace_id}` répond toujours avec les détections brutes
par trace, et le quality gate les compte toujours une par une. `limit`
s'applique aux lignes repliées, un pattern récurrent sur 100 traces ne
peut donc pas monopoliser la page.

**Paramètres de requête :**

| Nom             | Type    | Défaut  | Description                                                                                                                 |
|-----------------|---------|---------|-----------------------------------------------------------------------------------------------------------------------------|
| `service`       | string  | aucun   | Correspondance exacte sur le champ `finding.service`                                                                        |
| `type`          | string  | aucun   | Correspondance exacte sur `finding.type` en snake_case (ex. `n_plus_one_sql`, `redundant_sql`)                              |
| `severity`      | string  | aucun   | Correspondance exacte sur `finding.severity` en snake_case (`critical`, `warning`, `info`)                                  |
| `grouping`      | string  | aucun   | Correspondance exacte sur la valeur de grouping effective du finding, celle que porte son label Prometheus `grouping`       |
| `since_ms`      | integer | aucun   | Borne basse sur `stored_at_ms`, en millisecondes epoch Unix, incluse                                                        |
| `until_ms`      | integer | aucun   | Borne haute sur `stored_at_ms`, en millisecondes epoch Unix, incluse                                                        |
| `offset`        | integer | `0`     | Lignes repliées à sauter avant que `limit` s'applique, les pages qui précèdent celle-ci                                     |
| `limit`         | integer | `100`   | Nombre maximum d'entrées retournées, plafonné côté serveur à `1000` (les valeurs supérieures sont silencieusement ramenées) |
| `include_acked` | boolean | `false` | Retourne aussi les findings acquittés, chacun annoté d'un `acknowledged_by`. Avec `[daemon.ack] api_key` défini, `true` exige cette clé ou `[daemon] read_api_key`, comme `GET /api/acks`, et répond `401` sans elle |

Les paramètres inconnus sont ignorés. Les valeurs malformées (ex.
`limit=abc`) retournent un HTTP 400 avec un corps d'erreur généré par
axum. Une valeur vide ou blanche vaut une valeur absente :
`?grouping=&service=%20` liste tout, ce dont a besoin une variable
Grafana, puisque Grafana ignore une `allValue` vide et que le dashboard
livré envoie un simple espace pour `All`.

`grouping` compare la valeur de grouping effective du finding : le
premier `[detection] grouping_attributes` capturé sur ses spans, et la
valeur que porte le label `grouping` de `perf_sentinel_findings_total`,
si bien qu'une variable Grafana alimentée par
`label_values(..., grouping)` pilote cette API sans conversion. Il filtre
pendant le parcours du buffer, comme `service`.

`offset` saute des lignes repliées, après le filtre de sévérité et la
borne de delta, dans l'ordre du plus récent au plus ancien, si bien qu'un
listing au-delà du plafond de 1000 se lit page par page : `?limit=1000`,
puis `?limit=1000&offset=1000`. Le ring continue d'évincer et d'insérer
entre deux pages, une ligne peut donc franchir une frontière de page. Un
lecteur qui veut un ensemble stable resserre d'abord avec `grouping` et
`service`, ce qui est aussi ce qui fait tenir la plupart des pages sous
le plafond.

`since_ms` est la façon dont un collecteur demande un delta au lieu de
relire tout le buffer. Il s'applique après le repli, contre la détection
la plus récente de la ligne, donc `first_seen_ms` et `seen_count`
continuent de rapporter l'historique retenu entier plutôt que la tranche
comprise dans la fenêtre. Il ne défait pas l'éviction : une signature que
le buffer a déjà lâchée est perdue quelle que soit la borne, ce que
gouverne `max_retained_findings`.

`until_ms` fait du listing une fenêtre, `[since_ms, until_ms]` avec
`since_ms` valant par défaut le début du buffer, et le repli ne porte
alors que sur les détections comprises dans la fenêtre, donc
`first_seen_ms` et `seen_count` décrivent la fenêtre. Sans cela, un
pattern chronique qui tourne depuis une semaine correspondrait à toutes
les fenêtres d'incident jamais demandées, puisque après le repli son
enveloppe de vie les chevauche toutes. `since_ms` seul est un poll de
rattrapage : appliqué après le repli, contre la détection la plus
récente de chaque ligne, donc la ligne continue de rapporter son
historique retenu entier quelle que soit la borne.

Une réponse vide à une requête de fenêtre a deux causes, et
`/api/status` les distingue : comparez la borne basse de la fenêtre à
`oldest_finding_ms`. À partir d'elle, rien n'a brûlé. Avant elle, le
ring ne remonte plus si loin et l'archive NDJSON est la route restante,
voir [RUNBOOK-FR.md](RUNBOOK-FR.md).

Une page courte ne prouve pas que la fenêtre est vidée. Les lignes
acquittées sont écartées après que `limit` a déjà tronqué, donc avec le
défaut `include_acked=false` une fenêtre pleine peut revenir avec moins
de lignes que la limite. Un collecteur qui pagine sur le nombre de lignes
a intérêt à envoyer `include_acked=true` et à lire `acknowledged_by`
lui-même.

**Forme de la réponse :** tableau de `StoredFinding`. Chaque
`StoredFinding` contient :

- `finding` : la détection de PIRE sévérité de cette signature, en
  entier. La sévérité est dérivée par trace (12 répétitions = critique,
  6 = warning), la ligne porte donc le `trace_id` et le
  `pattern.occurrences` qui ont valu sa sévérité, et suivre ce
  `trace_id` reproduit le finding. Voir
  [le schéma `Finding`](#schéma-finding) ci-dessous. Le filtre
  `severity` s'applique à cette pire sévérité : un problème critique
  quelque part n'apparaît donc pas aussi sous `?severity=warning`, et
  `seen_count` compte toutes les détections de la signature, quelle que
  soit la sévérité de chacune.
- `stored_at_ms` : horodatage Unix entier en millisecondes de la
  détection la plus récente repliée dans cette entrée.
- `first_seen_ms` : horodatage Unix entier en millisecondes de la plus
  ancienne détection retenue pour cette signature (depuis 0.10.0). Sur
  un endpoint qui ne replie pas (`/api/findings/{trace_id}`), il vaut
  `stored_at_ms`.
- `seen_count` : combien de détections par trace cette entrée replie,
  `1` sur les endpoints qui ne replient pas (depuis 0.10.0). Il compte
  les détections encore présentes dans le ring buffer, pas toutes celles
  jamais faites : il baisse à mesure que les plus anciennes sortent
  au-delà de `max_retained_findings`, et repart à zéro au redémarrage du
  daemon. À lire comme "à quel point ce problème est présent dans la
  fenêtre retenue", jamais comme un total cumulé.

**Exemple :**

```bash
curl -sS "http://127.0.0.1:4318/api/findings?severity=warning&limit=2"
```

```json
[
  {
    "finding": {
      "type": "n_plus_one_sql",
      "severity": "warning",
      "trace_id": "trace-n1-sql",
      "service": "order-svc",
      "source_endpoint": "POST /api/orders/42/submit",
      "pattern": {
        "template": "SELECT * FROM order_item WHERE order_id = ?",
        "occurrences": 6,
        "window_ms": 250,
        "distinct_params": 6
      },
      "suggestion": "Use WHERE ... IN (?) to batch 6 queries into one",
      "first_timestamp": "2025-07-10T14:32:01.000Z",
      "last_timestamp": "2025-07-10T14:32:01.250Z",
      "green_impact": {
        "estimated_extra_io_ops": 5,
        "io_intensity_score": 6.0,
        "io_intensity_band": "high"
      },
      "confidence": "daemon_staging"
    },
    "stored_at_ms": 1776350162450
  },
  {
    "finding": {
      "type": "n_plus_one_http",
      "severity": "warning",
      "trace_id": "trace-n1-http",
      "service": "order-svc",
      "source_endpoint": "POST /api/orders/42/submit",
      "pattern": {
        "template": "GET /api/users/{id}",
        "occurrences": 6,
        "window_ms": 200,
        "distinct_params": 6
      },
      "suggestion": "Use batch endpoint with ?ids=... to batch 6 calls into one",
      "first_timestamp": "2025-07-10T14:32:01.000Z",
      "last_timestamp": "2025-07-10T14:32:01.200Z",
      "green_impact": {
        "estimated_extra_io_ops": 5,
        "io_intensity_score": 6.0,
        "io_intensity_band": "high"
      },
      "confidence": "daemon_staging"
    },
    "stored_at_ms": 1776350162450
  }
]
```

#### Schéma Finding

L'objet `finding` exposé par `/api/findings` et
`/api/findings/{trace_id}` est identique au JSON émis par
`perf-sentinel analyze --format json`. Champs stables à partir de
v0.4.1 :

| Champ             | Type               | Description                                                                                                                                                                                                                                                                        |
|-------------------|--------------------|------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| `type`            | string (enum)      | `n_plus_one_sql`, `n_plus_one_http`, `n_plus_one_messaging`, `redundant_sql`, `redundant_http`, `slow_sql`, `slow_http`, `slow_messaging`, `excessive_fanout`, `chatty_service`, `pool_saturation`, `serialized_calls`                                                             |
| `severity`        | string (enum)      | `critical`, `warning`, `info`                                                                                                                                                                                                                                                      |
| `trace_id`        | string             | Trace ID où le pattern a été détecté                                                                                                                                                                                                                                               |
| `service`         | string             | Service qui a émis l'anti-pattern                                                                                                                                                                                                                                                  |
| `source_endpoint` | string             | Endpoint entrant normalisé qui héberge le pattern, ou le cadre de code (`com.foo.PurgeJob.execute`) quand le point d'entrée ne porte aucun attribut HTTP                                                                                                                           |
| `pattern`         | object             | `{ template, occurrences, window_ms, distinct_params }`, plus `occurrences_by_service` (`{ service: nombre }`, depuis 0.18.0) seulement quand les spans du groupe viennent de plus d'un service, `service` figurant toujours parmi ses clés et les nombres sommant à `occurrences` |
| `suggestion`      | string             | Indication de remédiation lisible                                                                                                                                                                                                                                                  |
| `first_timestamp` | string (ISO 8601)  | Premier span du groupe détecté                                                                                                                                                                                                                                                     |
| `last_timestamp`  | string (ISO 8601)  | Dernier span du groupe détecté                                                                                                                                                                                                                                                     |
| `confidence`      | string (enum)      | `local_batch`, `ci_batch`, `daemon_staging`, `daemon_production`                                                                                                                                                                                                                   |
| `green_impact`    | object (optionnel) | `{ estimated_extra_io_ops, io_intensity_score, io_intensity_band }` quand le scoring green est activé                                                                                                                                                                              |
| `code_location`   | object (optionnel) | `{ function?, filepath?, lineno?, namespace? }` quand les attributs OTel `code.*` sont présents                                                                                                                                                                                    |
| `suggested_fix`   | object (optionnel) | `{ pattern, framework, recommendation, reference_url? }` quand le framework peut être inféré (Java/JPA en v1)                                                                                                                                                                      |

### GET /api/findings/{trace_id}

Retourne tous les findings dont le `trace_id` correspond au segment de
chemin, sous forme de tableau JSON. Même forme d'élément que
`/api/findings`. Le plafond strict de 1000 entrées s'applique (traces
pathologiques avec des centaines de clusters N+1). Contrairement à
`/api/findings`, cet endpoint ne replie PAS par signature : c'est le
chemin de triage d'une trace dont les spans ont déjà expiré de la
fenêtre, il répond donc avec chaque détection retenue de cette trace et
chaque entrée porte `seen_count: 1`.

**Paramètre de chemin :** `trace_id` (string, correspondance exacte).
Le segment est URL-décodé par axum avant comparaison.

**Forme de la réponse :** même `Vec<StoredFinding>` que `/api/findings`.
Un tableau vide `[]` est retourné quand le trace ID est inconnu
(l'endpoint ne renvoie pas 404).

**Exemple :**

```bash
curl -sS "http://127.0.0.1:4318/api/findings/trace-n1-sql"
```

```json
[
  {
    "finding": {
      "type": "n_plus_one_sql",
      "severity": "warning",
      "trace_id": "trace-n1-sql",
      "service": "order-svc",
      "source_endpoint": "POST /api/orders/42/submit",
      "pattern": {
        "template": "SELECT * FROM order_item WHERE order_id = ?",
        "occurrences": 6,
        "window_ms": 250,
        "distinct_params": 6
      },
      "suggestion": "Use WHERE ... IN (?) to batch 6 queries into one",
      "first_timestamp": "2025-07-10T14:32:01.000Z",
      "last_timestamp": "2025-07-10T14:32:01.250Z",
      "green_impact": {
        "estimated_extra_io_ops": 5,
        "io_intensity_score": 6.0,
        "io_intensity_band": "high"
      },
      "confidence": "daemon_staging"
    },
    "stored_at_ms": 1776350162450
  }
]
```

### GET /api/explain/{trace_id}

Retourne l'arbre de spans d'une trace encore présente dans la fenêtre
de corrélation du daemon (TTL par défaut : 30 secondes après l'arrivée
du dernier span de la trace). Utile pour déboguer une trace live juste
après son émission.

**Important :** les findings sont retenus dans le ring buffer longtemps
après que la trace elle-même a été évincée de la fenêtre. Cela veut
dire que `/api/findings/{trace_id}` continue à fonctionner pendant des
heures après que la trace a disparu, mais que `/api/explain/{trace_id}`
ne fonctionne que pendant la TTL de la fenêtre.

**Paramètre de chemin :** `trace_id` (string, correspondance exacte).

**Forme de la réponse (trace en mémoire) :** objet avec un tableau
`roots`. Chaque nœud décrit un span avec :

| Champ            | Type           | Description                                                                        |
|------------------|----------------|------------------------------------------------------------------------------------|
| `span_id`        | string         | Identifiant du span                                                                |
| `parent_span_id` | string \| null | Identifiant du span parent, `null` pour les spans racines                          |
| `service`        | string         | Service qui a émis le span                                                         |
| `operation`      | string         | Nom de l'opération (ex. `SELECT`, `GET`, `POST`)                                   |
| `template`       | string         | Requête SQL ou route HTTP normalisée                                               |
| `timestamp`      | string         | Horodatage de début ISO 8601                                                       |
| `duration_us`    | number         | Durée en microsecondes                                                             |
| `findings`       | array          | Findings rattachés à ce span, chacun `{ type, severity, suggestion, occurrences }` |
| `children`       | array          | Nœuds spans enfants, récursif                                                      |

**Forme de la réponse (trace inconnue ou évincée) :** un objet avec un
seul champ `error`.

**Exemples :**

```bash
# Trace encore en mémoire
curl -sS "http://127.0.0.1:4318/api/explain/trace-n1-sql"
```

```json
{
  "roots": [
    {
      "children": [],
      "duration_us": 800,
      "findings": [
        {
          "occurrences": 6,
          "severity": "warning",
          "suggestion": "Use WHERE ... IN (?) to batch 6 queries into one",
          "type": "n_plus_one_sql"
        }
      ],
      "operation": "SELECT",
      "parent_span_id": null,
      "service": "order-svc",
      "span_id": "span-1",
      "template": "SELECT * FROM order_item WHERE order_id = ?",
      "timestamp": "2025-07-10T14:32:01.000Z"
    }
  ]
}
```

```bash
# Trace pas en mémoire (évincée ou jamais vue)
curl -sS "http://127.0.0.1:4318/api/explain/trace-does-not-exist"
```

```json
{
  "error": "trace not found in daemon memory"
}
```

### GET /api/correlations

Retourne les corrélations temporelles cross-trace dont la q-value vaut au
plus `[daemon.correlation] fdr_alpha`, triées par q-value croissante, puis
par lift décroissant, puis par nombre de co-occurrences décroissant, puis
par source et cible, donc un même état se liste toujours dans le même
ordre. Tableau vide quand `[daemon.correlation] enabled = false` (défaut).
Plafonné à 1000 entrées.

La liste vient d'un instantané reconstruit au plus une fois par seconde
de l'horloge du lecteur, elle peut donc avoir jusqu'à 1 s de retard sur
le dernier lot. `/api/export/report` lit le même instantané.
[04-DETECTION-FR.md](design/04-DETECTION-FR.md#test-de-significativité-et-publication)
décrit le test derrière `p_value` et `q_value`.

**Paramètres de requête :** aucun.

**Forme de la réponse :** tableau de `CrossTraceCorrelation`. Chaque
entrée contient :

| Champ                      | Type   | Description                                                                                                        |
|----------------------------|--------|--------------------------------------------------------------------------------------------------------------------|
| `source`                   | object | Endpoint en tête, le finding à l'horodatage de premier span le plus ancien : `{ finding_type, service, template }` |
| `target`                   | object | Endpoint en queue, dont le premier span a démarré après `source` dans `lag_threshold_ms`                           |
| `co_occurrence_count`      | number | Nombre de co-occurrences dans la fenêtre roulante                                                                  |
| `source_total_occurrences` | number | Occurrences de `source` sur les mêmes seaux de fenêtre que `co_occurrence_count`, une rafale à moins de `lag_threshold_ms` d'écart comptée une fois |
| `confidence`               | number | Taux de déclenchement ([Donges et al. 2016](SOURCES-FR.md#donges-et-al-2016), éq. 4) : `co_occurrence_count / source_total_occurrences`, par rafale de sources |
| `expected_co_occurrences`  | number | Co-occurrences attendues si source et cible étaient indépendantes, sommées sur les strates de 30 s. Absent d'un daemon antérieur à 0.52.0 |
| `lift`                     | number | `co_occurrence_count / expected_co_occurrences`. Absent quand l'attendu vaut 0 et d'un daemon antérieur à 0.52.0 |
| `p_value`                  | number | Probabilité d'au moins `co_occurrence_count` co-occurrences sous l'indépendance, d'après le test de coïncidence stratifié. Absent d'un daemon antérieur à 0.52.0 |
| `q_value`                  | number | `p_value` ajustée pour le taux de fausses découvertes sur toutes les paires éligibles (`fdr_method`). Absent d'un daemon antérieur à 0.52.0. Des rafales ou un flux continu de sources peuvent la rendre trop petite, voir [LIMITATIONS-FR.md](LIMITATIONS-FR.md#corrélation-cross-trace) |
| `approximate`              | bool   | `true` quand la p-value repose sur une approximation, voir plus bas. Absent d'un daemon antérieur à 0.52.0 |
| `median_lag_ms`            | number | Lag médian en temps d'événement entre les horodatages de premier span de `source` et `target`                      |
| `first_seen`               | string | Horodatage ISO 8601 de la première co-occurrence, sur l'horloge d'analyse du daemon                                |
| `last_seen`                | string | Horodatage ISO 8601 de la co-occurrence la plus récente, sur l'horloge d'analyse du daemon                         |
| `sample_trace_id`          | string | Optionnel : dernier id de trace côté cible, omis en batch et baseline rejouée                                      |
| `source_sample_trace_id`   | string | Optionnel : id de trace côté source de la même co-occurrence, omis en batch et baseline rejouée                    |

**Exemple :**

```bash
curl -sS "http://127.0.0.1:4318/api/correlations"
```

```json
[
  {
    "source": {
      "finding_type": "redundant_sql",
      "service": "cache-svc",
      "template": "SELECT * FROM settings WHERE key = ?",
      "grouping_key": "k8s.namespace.name",
      "grouping_value": "prod-eu"
    },
    "target": {
      "finding_type": "n_plus_one_sql",
      "service": "order-svc",
      "template": "SELECT * FROM order_item WHERE order_id = ?",
      "grouping_key": "k8s.namespace.name",
      "grouping_value": "prod-eu"
    },
    "co_occurrence_count": 6,
    "source_total_occurrences": 8,
    "confidence": 0.75,
    "expected_co_occurrences": 1.4259259259259256,
    "lift": 4.207792207792209,
    "p_value": 0.0006448945351262023,
    "q_value": 0.007738734421514427,
    "approximate": false,
    "median_lag_ms": 1250.0,
    "first_seen": "2026-04-16T14:31:40.120Z",
    "last_seen": "2026-04-16T14:36:02.450Z",
    "sample_trace_id": "4bf92f3577b34da6a3ce929d0e0e4736",
    "source_sample_trace_id": "a3ce929d0e0e47364bf92f3577b34da6"
  }
]
```

Les chiffres de l'exemple découlent de huit strates pleines de 30 s consécutives, chacune avec une occurrence source et une occurrence cible, puis d'une neuvième strate pleine avec une cible, au `lag_threshold_ms` par défaut de 5000. Une source coïncide alors par hasard avec une probabilité de 77/432, environ 0,178 : on attend 1,43 co-occurrence sur 8, et 6 donnent un lift de 4,2. La paire est la seule candidate d'une famille de 12 paires éligibles, les onze autres comptant avec p = 1, donc sa q-value vaut 12 fois sa p-value.

`approximate` vaut `true` quand une strate contient plus de sources qu'il n'en tient à `lag_threshold_ms` d'écart, ce que seuls des findings reçus dans le désordre ou horodatés dans le futur produisent, quand plus de 200 occurrences sources font passer la queue à une approximation normale, quand `expected_co_occurrences` vaut 0 alors que la paire a coïncidé, ou quand `2 × lag_threshold_ms` dépasse la strate de 30 s. `false` ne rend pas la p-value exacte : pour des findings reçus dans l'ordre, avec une rafale de sources comptée une fois, le modèle penche vers des p-values plus grandes, et dans le désordre, ce qui arrive à l'intérieur de chaque tick d'éviction du daemon, des sources à moins de `lag_threshold_ms` d'écart peuvent compter chacune et la rendre trop petite, voir [04-DETECTION-FR.md](design/04-DETECTION-FR.md#test-de-significativité-et-publication).

`grouping_key` et `grouping_value` portent l'attribut et la valeur de regroupement effectifs du côté concerné. Les deux sont omis quand les spans ne portent aucun attribut de regroupement configuré. Deux findings dont la clé ou la valeur de regroupement diffère ne sont jamais appariés : une corrélation décrit toujours un seul déploiement.

### GET /api/export/report

Snapshot de l'état courant en mémoire du daemon sous forme de JSON `Report`, avec la même forme que `perf-sentinel analyze --format json`. Le dashboard HTML `perf-sentinel report` post-mortem peut ingérer ce snapshot du daemon live via HTTP par simple composition shell.

La section `analysis` reflète les compteurs du daemon sur toute sa durée de vie (cumulatifs depuis le démarrage). Le champ `green_summary` est rafraîchi par l'event loop après chaque batch (régions, top offenders, ratio d'I/O évitables, chiffres CO2, scoring config). Le snapshot porte une photo CO2 vivante de ce batch (voir **Portée du snapshot** plus bas pour ce qu'elle couvre et ne couvre pas). Le bandeau de chips et l'onglet GreenOps du dashboard HTML apparaissent sur les daemons configurés avec Electricity Maps. La quality gate est évaluée sur le snapshot, contre les findings vivants et les seuils figés au démarrage du daemon, donc `quality_gate.passed` porte le même verdict que celui du pipeline batch sur cet état. Voir `docs/FR/design/05-GREENOPS-AND-CARBON-FR.md` pour le récit complet du chemin d'audit.

**Portée du snapshot.** Deux populations coexistent dans le payload, et les confondre fausse les chiffres carbone de plusieurs ordres de grandeur. `findings` est plafonné par `[daemon] max_export_findings` (défaut 1000, surchargeable au lancement par `watch --max-export-findings`), les plus récents : un daemon qui retient 46 000 findings en exporte 2 %, couvrant les dernières minutes plutôt que son uptime. `green_summary` n'est pas un agrégat sur ces findings : c'est le dernier résumé par batch écrit par l'event loop, donc ses valeurs absolues (`total_io_ops`, `co2`, `energy_kwh`) décrivent un batch, tandis que ses ratios restent représentatifs. La `quality_gate` compte donc les règles sur findings depuis la tranche exportée et lit `io_waste_ratio` sur ce batch. L'endpoint énonce ces deux faits dans `warning_details` sous le kind `snapshot_scope`, que le dashboard HTML affiche dans son bandeau. La sortie batch ne porte aucun de ces avertissements : là, tous les chiffres viennent de la même passe sur l'entrée.

**Comportement cold-start.** Quand le daemon n'a encore traité aucun événement, l'endpoint retourne `200 OK` avec une enveloppe Report vide : `findings: []`, `green_summary: GreenSummary::disabled(0)`, et `warnings: ["daemon has not yet processed any events"]`. Avant 0.5.16 ce chemin retournait `503 Service Unavailable`, ce qui faisait basculer les sondes Kubernetes et confondait les scripts CI qui traitent 5xx comme un problème de santé du daemon. L'enveloppe vide permet aux clients de distinguer "cold start" de "événements vus, zéro finding" (ce dernier retourne `200` sans chaîne d'avertissement et avec `analysis.events_processed > 0`) sans déclencher un code de statut trompeur. La double garde (`events_processed_total > 0` ET `traces_analyzed_total > 0`) est conservée en interne pour que le snapshot reste cohérent durant la fenêtre `trace_ttl_ms / 2` entre le premier événement ingéré et le premier tick d'éviction.

**Arbres de spans.** Le snapshot porte les spans masqués des traces que ses findings désignent, sous `embedded_traces`, pour que `perf-sentinel report --input <snapshot>` dessine encore l'arbre de l'onglet Explain. Ils viennent d'un buffer circulaire distinct dimensionné par `[daemon] max_retained_traces` (défaut 50), pas de la fenêtre de corrélation, qui lâche les spans d'une trace quelques secondes après sa fin. C'est pourquoi `/api/explain/{trace_id}` ne répond que sur une trace vivante alors qu'un rapport exporté continue de fonctionner. Un finding dont la trace est sortie du buffer est exporté normalement, et le dashboard signale alors l'arbre comme absent. Seuls des champs masqués voyagent : le template normalisé, jamais la requête brute. Mettez `max_retained_traces = 0` pour n'exporter que les findings.

**Métrique Prometheus.** Chaque requête incrémente `perf_sentinel_export_report_requests_total`, les opérateurs peuvent donc suivre la fréquence des snapshots dans un dashboard ou alerter dessus.

Exemple :

```bash
# Matérialiser un snapshot daemon live en dashboard HTML
curl -s http://daemon.internal:4318/api/export/report \
    | perf-sentinel report --input - --output report.html
```

La sous-commande `report` auto-détecte la forme JSON : un tableau de premier niveau est traité comme des événements de trace (passés dans normalize + detect + score), un objet de premier niveau est traité comme un Report pré-calculé (pris tel quel). L'onglet Correlations du dashboard HTML s'active automatiquement quand le Report produit par le daemon porte des `correlations` non vides.

### POST /api/findings/{signature}/ack

Acquitter un finding au runtime. La signature est la forme canonique
`<finding_type>:<service>:<sanitized_endpoint>:<sha256-prefix>`
produite par la même logique de hash que le workflow TOML CI (voir
`docs/FR/ACKNOWLEDGMENTS-FR.md`). Disponible depuis 0.5.20.

Le daemon maintient un store JSONL append-only à
`~/.local/share/perf-sentinel/acks.jsonl` par défaut (configurable via
`[daemon.ack] storage_path`). Le store est rejoué et compacté à chaque
redémarrage du daemon, donc une succession d'acks et de révocations ne
peut pas s'accumuler à l'infini.

**En-têtes :**

- `Content-Type: application/json` (requis, même avec un corps vide).
- `X-User-Id: <identifiant>` (optionnel, alimente le champ d'audit
  `by` avec priorité sur le corps JSON, repli sur `"anonymous"`).
- `X-API-Key: <secret>`, ou `Authorization: Bearer <secret>` portant la
  même clé (requis uniquement quand `[daemon.ack] api_key` est défini
  dans la config daemon, comparaison en temps constant, `[daemon]
  read_api_key` est refusée ici).

**Corps (tous champs optionnels) :**

```json
{
  "by": "alice@example.com",
  "reason": "deferred to next quarter, see TICKET-1234",
  "kind": "other",
  "expires_at": "2026-08-01T00:00:00Z"
}
```

`kind` dit pourquoi le finding est acquitté : `false_positive`,
`intentional` ou `other`, voir les [types d'acquittement](ACKNOWLEDGMENTS-FR.md#types-dacquittement).
Il est enregistré avec l'ack et listé par `GET /api/acks`. L'orthographe
de la CLI, `false-positive`, est acceptée et enregistrée comme
`false_positive`. Toute autre valeur répond `422`, et le corps en texte
brut nomme la valeur et celles qui sont admises. Sans `kind`, l'ack n'a
pas de type, comme avant. Un daemon antérieur à 0.52.0 ignore le champ.

**Réponses :**

| Statut | Condition                                                          |
|--------|--------------------------------------------------------------------|
| 201    | Ack créé                                                           |
| 400    | Corps JSON malformé, ou signature hors du format canonique         |
| 401    | `[daemon.ack] api_key` est défini, en-tête manquant ou mauvais     |
| 409    | Déjà acquittée, côté daemon ou par la baseline TOML CI (plus bas)  |
| 415    | `Content-Type: application/json` manquant                          |
| 422    | JSON valide, mais un champ ne parse pas, `expires_at` ou `kind`    |
| 500    | L'écriture dans le store a échoué, `ack store write failed` dans le corps |
| 503    | `[daemon.ack] enabled = false`, le store ack runtime est hors ligne |
| 507    | Un plafond du store est atteint, le corps dit lequel (plus bas)    |

Le `415`, le `422` et le `400` de corps malformé viennent de
l'extracteur JSON, avant toute vérification de la clé d'API et du
store, donc leur corps est du texte brut et non la forme
`{"error": ...}` de toutes les autres lignes d'ici.

Un `409` nomme sa cause. `already acked` se lève par un `DELETE`. Une
signature tenue par une baseline TOML CI active répond plutôt
`signature is acked by the CI TOML baseline, edit the file via PR
review`, et un `DELETE` y répond `404`. Seule une PR contre le fichier
la lève. Voir "Interop TOML et JSONL" plus bas.

Un `507` nomme son plafond dans le corps d'erreur, et les trois plafonds
vivent dans `crates/sentinel-core/src/daemon/ack.rs`. `active ack limit
reached` est `MAX_ACTIVE_ACKS`, 10 000 acks actifs gardés en mémoire,
libéré en révoquant les acks qui ne s'appliquent plus et, au
redémarrage, en jetant ceux qui ont expiré mais comptent encore.
`GET /api/acks` ne sert que 1000 lignes au plus et masque ces
entrées expirées, donc au plafond le redémarrage est la sortie fiable.
`ack file size cap reached` est `MAX_ACKS_FILE_BYTES`, 64 Mio de
`acks.jsonl`, que seule la compaction au redémarrage décrite plus haut
libère. `ack entry size cap reached` est `MAX_ACK_ENTRY_BYTES`, 4 Kio
par ligne JSONL sérialisée. `by` et `reason` sont d'abord tronqués à
leurs propres plafonds, donc un champ trop long est accepté et
raccourci plutôt que refusé, et le plafond de ligne ne se déclenche que
quand l'échappement JSON fait dépasser 4 Kio à ce qui reste.

Un `500` est le cas attrape-tout d'une écriture que le daemon n'a pas pu
mener à bien, une erreur du système de fichiers par exemple. Le corps de
la réponse reste `ack store write failed` et le daemon journalise
l'erreur sous-jacente.

**Exemple :**

```bash
SIG="n_plus_one_sql:order-svc:_api_v1_orders:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
curl -fsS -X POST "http://127.0.0.1:4318/api/findings/${SIG}/ack" \
  -H "Content-Type: application/json" \
  -H "X-User-Id: alice@example.com" \
  -d '{"reason":"deferred to next quarter","expires_at":"2026-08-01T00:00:00Z"}'
# 201 Created
```

Après un ack réussi, `GET /api/findings` filtre l'entrée par défaut.
Passer `?include_acked=true` pour la voir réapparaître avec une
annotation `acknowledged_by`.

### DELETE /api/findings/{signature}/ack

Révoquer un ack daemon précédemment créé. Mêmes en-têtes d'authentification
que `POST`. Le finding correspondant réapparaît dans `GET /api/findings`
immédiatement.

**Réponses :**

| Statut | Condition                                              |
|--------|--------------------------------------------------------|
| 204    | Ack révoqué                                            |
| 400    | La signature ne correspond pas au format canonique     |
| 401    | Clé d'API requise et manquante ou mauvaise             |
| 404    | La signature n'est pas actuellement acquittée côté daemon |
| 500    | L'écriture dans le store a échoué, `ack store write failed` |
| 503    | Store ack runtime hors ligne                           |

Une révocation ne répond jamais `507`. Elle ajoute sa propre ligne,
donc à `MAX_ACKS_FILE_BYTES` cet ajout rate et la réponse ici est
`500`, voir les plafonds sous `POST` plus haut.

Cet endpoint ne révoque que les acks daemon. Les acks TOML CI
sont en lecture seule au runtime et nécessitent une PR contre le
fichier `.perf-sentinel-acknowledgments.toml` pour être supprimés.

### GET /api/acks

Retourne le tableau des acks runtime actifs (post-replay, post-filtre
d'expiration), triés par signature. Lecture seule, mais protégée dès que les écritures d'acks
le sont : quand `[daemon.ack] api_key` est défini, cet endpoint exige un
en-tête `X-API-Key` correspondant ou un `Authorization: Bearer`,
portant la clé d'ack ou, depuis 0.20.0, `[daemon] read_api_key`, et
renvoie `401` sans lui. La piste d'audit des acks expose les identités
des relecteurs, les raisons et les signatures de findings, donc la clé
configurée gouverne aussi les lectures.

**Paramètres de requête :**

- `include_toml` (depuis 0.24.0) : `true` liste aussi les acks actifs
  de la baseline TOML CI, et chaque ligne porte alors une `source`,
  `daemon` ou `toml`. Par défaut `false`, ce qui laisse la réponse
  ci-dessous telle qu'elle a toujours été. Une valeur qui n'est pas un
  booléen renvoie `400`, après le contrôle de la clé. Un daemon
  antérieur à 0.24.0 ignore le paramètre.

**Réponse :** tableau d'objets, un par ack actif :

```json
[
  {
    "action": "ack",
    "signature": "n_plus_one_sql:order-svc:_api_v1_orders:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
    "by": "alice@example.com",
    "reason": "kept on purpose, see ADR-0042",
    "at": "2026-05-04T13:30:00Z",
    "expires_at": "2026-08-01T00:00:00Z",
    "kind": "intentional"
  }
]
```

`kind` n'est présent que si l'ack en a un : les acks écrits avant 0.52.0
et ceux postés sans lui n'ont pas de clé `kind`.

Avec `include_toml=true` :

```json
[
  {
    "action": "ack",
    "signature": "n_plus_one_sql:order-svc:_api_v1_orders:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
    "by": "alice@example.com",
    "reason": "kept on purpose, see ADR-0042",
    "at": "2026-05-04T13:30:00Z",
    "expires_at": "2026-08-01T00:00:00Z",
    "kind": "intentional",
    "source": "daemon"
  },
  {
    "action": "ack",
    "signature": "slow_sql:billing-svc:GET__invoices:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
    "by": "ci-bot",
    "reason": "detector misreads the batched call",
    "at": "2026-05-04",
    "expires_at": "2026-12-31T23:59:59Z",
    "kind": "false_positive",
    "source": "toml"
  }
]
```

Une ligne `toml` reporte l'entrée de la baseline sur les mêmes champs.
`by` est son `acknowledged_by`. `at` est son `acknowledged_at` tel que
le fichier l'écrit, qui n'est pas forcément un horodatage. `expires_at`
est la fin de son jour d'expiration en UTC. `kind` est son `kind`, soit
`false_positive`, `intentional` ou `other`, et absent quand l'entrée n'en
a pas. Ses champs `service` et `source_endpoint` ne sont pas servis, et une entrée expirée est écartée.
La liste contient au plus 1000 lignes, les acks du daemon d'abord, puis
la baseline triée par signature : une baseline qui dépasse le plafond
perd sa fin.

Les lignes de la baseline exposent les relecteurs et les raisons de tout
le fichier, pas seulement des findings que ce daemon a vus. La même clé
les protège, et un daemon sans clé les sert comme le reste de son API.

Sans le paramètre, cet endpoint n'expose que les acks JSONL côté daemon.
Le paramètre sert un lecteur qui reflète l'état des acks, comme le Hub.
`perf-sentinel ack list`, le panneau live du rapport HTML et le tableau
Grafana gardent la liste du daemon seul, parce qu'un ack de la baseline
ne se révoque pas par l'API. Par finding,
`GET /api/findings?include_acked=true` et son champ
`acknowledged_by.source` montrent toujours les deux sources unifiées.

### POST /api/incidents

Donner au daemon le moment où un service observé est tombé ou a saturé,
pour qu'il fige les findings de la fenêtre qui a précédé (depuis 0.20.0).
Opt-in via `[daemon.incidents]`, `503` quand la section est absente.

**Pourquoi cela existe.** Perf Sentinel ne détecte pas un crash et ne
peut pas voir la mémoire d'un service observé : il n'a aucun chemin
d'ingestion de métriques OTLP, et un service qui sature continue en
général d'émettre des spans, plus lentement. Votre alerting possède le
moment. Perf Sentinel possède les findings d'une période et il est le
seul à pouvoir les capturer avant que le ring ne les évince, ce qui
prend quelques minutes sur une flotte chargée.

**Corps :** l'enveloppe webhook d'Alertmanager, et elle seule. C'est la
seule forme qu'un opérateur ne peut pas produire autrement,
`webhook_config` n'ayant aucun modèle de corps, alors que n'importe quel
script l'émet avec `curl`. Pointer un receiver sur cette URL suffit :

```yaml
receivers:
  - name: perf-sentinel
    webhook_configs:
      - url: http://perf-sentinel:4318/api/incidents
        http_config:
          http_headers:
            X-API-Key:
              secrets: [ "<the [daemon.incidents] api_key>" ]
```

L'authentification est l'en-tête `X-API-Key` ou `Authorization: Bearer`
portant la même clé, l'un ou l'autre, comparé en temps constant. La clé
d'écriture satisfait les deux verbes et `[daemon] read_api_key` satisfait
le `GET` seul, donc Grafana et le Hub ne détiennent jamais la clé qui
peut faire un `POST`. `http_headers` exige Alertmanager 0.27 ou plus
récent. En dessous, la même configuration brute porte la clé en
`http_config.authorization`, que cette route accepte.

Le Bearer s'adresse aux appelants serveur à serveur. La couche CORS
annonce `x-api-key` mais pas `authorization`, donc un client navigateur
d'une autre origine est refusé dès la requête de pré-vérification CORS
(preflight) et continue d'utiliser l'en-tête.

Le Bearer existe pour les deux opérateurs Kubernetes qui génèrent un
receiver, parce qu'aucun ne sait envoyer un en-tête libre. Le
`AlertmanagerConfig` de prometheus-operator n'en a aucun en 0.86. Le
`VMAlertmanagerConfig` de l'opérateur VictoriaMetrics n'en nomme aucun
non plus : son `http_config` est un objet ouvert, donc le serveur d'API
accepte ce qu'on y écrit et l'opérateur ne rend que les champs qu'il
connaît. Un webhook part alors sans identifiant, et la livraison répond
401 sans que rien ne dise pourquoi. Les deux CRD portent en revanche un
jeton Bearer. Des règles et des receivers prêts à l'emploi pour les deux
vivent dans
[`examples/incident-alerts-prometheus-operator.yaml`](../../examples/incident-alerts-prometheus-operator.yaml)
et [`examples/incident-alerts-victoriametrics-operator.yaml`](../../examples/incident-alerts-victoriametrics-operator.yaml),
avec la dérivation du `service` à l'échelle d'un parc que ces trois
libellés réclament.

Trois libellés sont lus, tous configurables :

| Libellé                              | Défaut               | Signification                                                                                                                                                                                                                           |
|--------------------------------------|----------------------|-----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| `[daemon.incidents] service_label`   | `service`            | Le nom de service Perf Sentinel. C'est la clé de jointure avec les findings, une alerte qui ne le porte pas est refusée                                                                                                                 |
| `[daemon.incidents] kind_label`      | `perf_sentinel_kind` | L'un de `oom_kill`, `memory_saturation`, `restart`, `deploy`, `other`. Tout le reste vaut `other`                                                                                                                                       |
| `[daemon.incidents] namespace_label` | `namespace`          | Optionnel. Sa valeur est portée sur l'incident comme `namespace`, restreint le gel aux findings de ce namespace (voir plus bas) et c'est sur elle que filtre le paramètre `namespace` de `GET /api/incidents`. Jamais un motif de refus |
| `[daemon.incidents] saturation_annotation` | `perf_sentinel_saturation` | Annotation lue comme `saturation` de l'incident, un nombre nu lu comme un ratio ou un nombre suivi de `%` lu comme un pourcentage, plafonné à 1. Tout le reste est ignoré |
| `[daemon.incidents] ignored_kinds`   | `["deploy", "restart"]` | Pas un libellé : les genres dont les alertes sont acquittées puis écartées, jamais gelées ni gardées. `[]` enregistre tous les genres |

**Un incident avec un namespace fige les findings de ce namespace.** Un
déploiement d'un même service sur plusieurs tenants déclenche une alerte
par namespace, et chaque incident porte les findings de son propre
tenant, pas ceux de tous. Le gel écarte un finding dont le regroupement
nomme un autre `k8s.namespace.name`, quelle que soit la place de cet
attribut dans `[detection] grouping_attributes`, et garde celui qui ne
porte pas cet attribut, puisque rien ne le place ailleurs. Il ne se
restreint donc qu'avec `k8s.namespace.name` parmi `grouping_attributes`,
que la liste par défaut met en premier : regroupé par un autre attribut
seulement, un incident fige les findings du service comme il le ferait
sans namespace, et le daemon le signale au démarrage. Une alerte sans
namespace fige les findings du service dans tous les namespaces.

Un `deploy` est posté pour la même raison qu'un `restart` : figer ce qui
brûlait déjà avant le déploiement, et pour qu'un redémarrage provoqué par
le déploiement ne se lise pas comme un crash. Le genre est lu, jamais
deviné. Le dériver d'`alertname` par mots-clés serait une heuristique que
personne ne verrait échouer, donc un opérateur qui veut un genre précis
écrit le libellé sur sa règle d'alerte :

```yaml
- alert: PodOOMKilled
  expr: increase(kube_pod_container_status_restarts_total[5m]) > 0
        and on(pod) kube_pod_container_status_last_terminated_reason{reason="OOMKilled"} == 1
  labels:
    service: cart-svc
    perf_sentinel_kind: oom_kill
```

**Réponse :** ce qu'a fait la livraison, pour qu'un `service_label` mal
configuré se voie dans un corps plutôt que dans le silence.

```json
{ "recorded": 1, "repeated": 0, "ignored": 0, "rejected_no_service": 0,
  "rejected_unparsable_time": 0, "rejected_overflow": 0 }
```

`recorded` compte les nouveaux incidents, `repeated` les livraisons d'un
incident déjà détenu, qu'elles l'aient fermé ou n'aient rien changé.
`ignored` compte les alertes d'un genre que `[daemon.incidents]
ignored_kinds` écarte, `deploy` et `restart` par défaut, actives ou
résolues : rien n'est gelé ni gardé pour elles, et
`perf_sentinel_incidents_ignored_total{kind}` les compte aussi. Une
livraison porte plusieurs alertes et une mauvaise alerte ne doit pas
faire perdre les autres, donc chacune est comptée plutôt que de faire
échouer la requête. Le statut est `200` même quand toutes ont été
refusées, ce dont Alertmanager a besoin pour cesser de réessayer.
`startsAt` est un RFC 3339 avec n'importe quel décalage, tel que Go le
sérialise, et tout le reste compte comme `rejected_unparsable_time`. Une
livraison porte au plus 1000 alertes, et le reste compte comme
`rejected_overflow`. Chaque refus d'alerte est journalisé. Chaque refus,
le 401 compris, est compté dans
`perf_sentinel_incidents_rejected_total{reason}`, parce qu'Alertmanager
jette ce corps et ne réessaie jamais un 4xx. Un groupe encore actif est
renvoyé au `group_interval` suivant, donc le 401 se répète jusqu'à la
correction de l'en-tête, et la capture est alors ce que le ring détient
encore. Les valeurs de libellés sont nettoyées de leurs espaces, donc
une valeur YAML entre guillemets avec un espace final se joint quand
même.

**La fenêtre se ferme après l'incident, pas dessus.** Un finding est
horodaté quand sa trace est analysée, ce qui arrive une fois la trace
sortie de la fenêtre vivante, un `trace_ttl_ms` après son dernier span.
Les traces vivantes au moment du crash, celles qu'un post-mortem veut le
plus, sont donc horodatées après `startsAt`, et la fenêtre est
`[at_ms - lookback_ms, at_ms + 2 * trace_ttl_ms]`. Le premier gel a lieu
à la réception, en général avant que ces traces soient analysées. Une
passe de consolidation résout ensuite à nouveau la même fenêtre un TTL
après sa fermeture, une fois que l'analyse qui horodate ces traces a
rattrapé son retard, et fusionne le résultat par signature : des lignes
peuvent s'ajouter et des comptes monter, jamais disparaître. La borne haute est
sur l'horloge d'analyse, donc pour un `restart` ou un `oom_kill` dont le
remplaçant sert dans les `trace_ttl_ms` qui suivent `startsAt`, ses
premières traces se replient dans les mêmes lignes. Une signature
d'avant le crash garde son `first_seen_ms` et gagne leur compte, et une
ligne dont le `first_seen_ms` dépasse `at_ms` n'a brûlé qu'après le
redémarrage.

Le repostage est idempotent et ne dégrade jamais. L'id est un `sha2` sur
`service|kind|at_ms`, puis `|namespace` quand l'alerte en portait un,
donc un enregistrement sans namespace garde son id. Alertmanager qui
répète une alerte active à chaque `repeat_interval` résout à nouveau une
fenêtre fixe contre un ring qui ne fait qu'évincer, donc la première
capture est conservée et une répétition ne peut qu'ajouter une fin. Une
livraison `resolved` pose `ended_at_ms`, à condition que `endsAt` ne
précède pas `startsAt`.
`perf_sentinel_incidents_total{kind}` compte des incidents, pas des
livraisons. Deux livraisons d'une même alerte nouvelle qui se font la
course l'enregistrent une fois et l'archivent une fois.

### GET /api/incidents

Les incidents enregistrés, du plus récent au plus ancien, chacun avec ses
findings, figés à la réception et fusionnés une fois par la passe de
consolidation (leur seul compte avec `findings=false`). La clé du `POST`
ou `[daemon] read_api_key`. Alimente l'onglet Incidents de
`perf-sentinel query monitor` et la sous-commande
`perf-sentinel query incidents`.

**Paramètres de requête :** `service` et `namespace` (correspondance
exacte), `offset` (défaut 0), `limit` (défaut 50, plafonné à 100, chaque
incident portant jusqu'à 1000 findings). Paginez avec `offset` pour
atteindre les incidents plus anciens.
`id` (depuis 0.24.0) renvoie ce seul incident dans un tableau d'un
élément, ou `[]` quand le ring ne le détient pas, et `service`,
`namespace`, `offset` et `limit` sont alors ignorés.
`findings=false` renvoie chaque incident sans son tableau `findings` et
avec `finding_count` à sa place, par `id` comme par page, pour une liste
qui a besoin du compte et non des findings qu'une page d'incidents a
figés. Absent ou `true`, l'enregistrement complet. Toute autre valeur
répond 400, et seulement une fois la clé acceptée, si bien qu'un
appelant sans elle reçoit toujours 401.

**Forme de la réponse :** tableau d'objets :

| Champ               | Type   | Description                                                                                              |
|---------------------|--------|----------------------------------------------------------------------------------------------------------|
| `id`                | string | 32 caractères hexadécimaux sur `service\|kind\|at_ms`, puis `\|namespace` quand l'alerte en portait un   |
| `service`           | string | Le service concerné                                                                                      |
| `namespace`         | string | La valeur du `namespace_label` de l'alerte, absent quand l'alerte n'en portait pas                       |
| `kind`              | string | L'un des cinq genres                                                                                     |
| `at_ms`             | number | Début, en millisecondes epoch Unix                                                                       |
| `ended_at_ms`       | number | Fin, absent tant que l'alerte est active                                                                 |
| `detail`            | string | Le `summary` ou la `description` de l'alerte, assaini et plafonné à 512 octets, absent si aucun des deux |
| `saturation`        | number | Saturation de la ressource, un ratio dans `[0, 1]`, absente si l'alerte n'en portait pas ou si elle était illisible |
| `window_from_ms`    | number | `at_ms` moins `[daemon.incidents] lookback_ms`                                                           |
| `window_to_ms`      | number | `at_ms` plus deux `trace_ttl_ms`, voir plus haut                                                         |
| `oldest_finding_ms` | number | Plus ancien finding que le ring détenait à la capture, absent s'il était vide                            |
| `findings`          | array  | Objets `StoredFinding`, repliés sur la seule fenêtre, fusionnés une fois par la consolidation            |
| `finding_count`     | number | Nombre de findings figés, à la place de `findings` avec `findings=false`                                 |

**Lisez `oldest_finding_ms` avant de faire confiance à un tableau
`findings` court.** En dessous de `window_from_ms`, la capture est
complète. Au-dessus, le ring avait déjà évincé une partie de la fenêtre
et le tableau est en deçà de ce qui a brûlé, ce à quoi l'archive NDJSON
peut encore répondre. Voir [RUNBOOK-FR.md](RUNBOOK-FR.md).

**Le ring est en mémoire.** Un événement mémoire au niveau du nœud qui
tue le service observé emporte souvent un daemon colocalisé, donc
l'incident qui expliquerait la panne peut être détruit par la panne.
Posez `[daemon.incidents] archive_path` pour ajouter chaque nouvel
incident, fermeture et consolidation à un fichier JSON par lignes, ouvert
au démarrage et écrit par une seule tâche pour que les enregistrements ne
s'entrelacent jamais. Le daemon le relit au démarrage, avant de servir,
et recharge dans le ring le dernier enregistrement de chaque id, jusqu'à
`max_retained` incidents, donc le listing survit à un redémarrage. Sans
archive le ring meurt avec le daemon : collectez cet endpoint si
l'enregistrement doit survivre au nœud.

### GET /api/detections

Combien de fois chaque signature de finding a été détectée, par jour UTC
(depuis 0.37.0). `/api/findings` replie une signature en une ligne,
cette route compte chaque détection que le daemon en a faite. Les
comptes vivent dans le registre de détections en mémoire du daemon,
configuré par `[daemon.detections]` (actif par défaut, voir
[CONFIGURATION-FR.md](CONFIGURATION-FR.md#daemondetections-optionnel-depuis-0370)).
Derrière la même clé de lecture que `/api/findings`. Avec
`[daemon.detections] enabled = false`, la route répond `503` avec
`{"error": "detection ledger disabled"}`.

Un jour est un jour epoch UTC, les millisecondes Unix divisées par
`86400000`, lues sur l'horloge du daemon au moment où le lot est
analysé. Le registre garde `retained_days` jours, aujourd'hui compris,
et abandonne les plus anciens. Un redémarrage ouvre un nouveau registre
avec un nouveau `ledger_id`, dont le premier jour est un `gap`.

**Paramètres de requête :**

- `since_day` : premier jour du parcours, le `oldest_day` du registre
  quand il est absent.
- `after` : le `next_after` de la page précédente, `<jour>:<signature>`.
  La page commence strictement après cette ligne. Le daemon le coupe à
  son premier `:`, puisqu'une signature porte ses propres deux-points.
  Encodez-le en pourcent : un nom de service ou d'endpoint peut contenir
  un caractère que la query string réserve, comme `&`, `#`, `+` ou `%`.
  Sans `:` ou avec un jour qui n'est pas un nombre, `400`.
- `split` : `grouping` répond une ligne par (jour, signature, grouping)
  au lieu d'une par (jour, signature), voir plus bas. Toute autre valeur
  répond `400` avec `{"error": "split must be grouping"}`.
- `after_grouping` : le `next_after_grouping` de la page précédente, lu
  seulement avec `split=grouping` et `after`, vide quand il est absent.
  Encodez-le en pourcent comme `after`.
- `limit` : lignes par page, 1000 par défaut. Aucune page ne porte plus
  de 5000 lignes, et un `limit` à 0 ou au-delà de 5000 répond `400`. Une
  page s'arrête aussi vers 4 Mio de JSON, avant `limit` quand les
  signatures sont longues ou les objets de jour volumineux.

**Forme de la réponse :** un objet :

| Champ            | Type           | Description                                                                          |
|------------------|----------------|--------------------------------------------------------------------------------------|
| `ledger_id`      | string         | UUID de ce registre, nouveau à chaque démarrage du daemon                            |
| `started_ms`     | number         | Démarrage de ce registre, en millisecondes epoch Unix                                |
| `current_day`    | number         | Jour le plus récent que détient le registre                                          |
| `oldest_day`     | number         | Jour le plus ancien que détient le registre                                          |
| `sealed_through` | number ou null | Dernier jour scellé au moment de la page, `null` avant le premier                    |
| `counts`         | array          | `{ day, signature, detections, extra_io_ops, below_threshold_passes }`, par ordre croissant (jour, signature) |
| `days`           | array          | Un objet par jour, voir plus bas                                                     |
| `next_after`     | string ou null | Curseur de la page suivante, `null` sur la dernière                                  |

`extra_io_ops` additionne les opérations d'I/O évitables des détections
comptées. Il est absent quand le scoring green est coupé, ce qui dit que
l'I/O est inconnue, pas nulle.

`below_threshold_passes` compte, pour une signature que PerfSentinelHub
a demandé au daemon de surveiller (voir le push des détections dans
[CONFIGURATION-FR.md](CONFIGURATION-FR.md#daemonhub_export-optionnel)),
les passages vus ce jour-là au seuil ou en dessous : un span pour
`slow_*`, les enfants d'un parent pour `excessive_fanout`, les appels
sortants d'une trace pour `chatty_service`, les requêtes concurrentes
d'un service dans une trace pour `pool_saturation`, la plus longue
chaîne d'un parent pour `serialized_calls`. Absent quand il vaut 0. Une
signature surveillée peut avoir une ligne avec `detections: 0` ; ces
lignes ont leur propre plafond, `max_signatures_per_day` par jour, et ne
prennent jamais la place d'une signature détectée, si bien qu'un jour
peut lister jusqu'à deux fois ce nombre de lignes, plus la ligne sans
grouping de chaque signature déjà comptée dans un grouping. Seuls les types à
seuil sont surveillés. Limites : un fanout ou un parent sérialisé hors
de la trace correspond moins souvent, et un compte de passages ne
prouve jamais l'absence de détection sur un autre daemon.

**Découpage par grouping :** une ligne compte une signature dans un
grouping, la valeur de grouping effective du finding (par exemple un
namespace Kubernetes), vide quand il n'en a pas. Sans `split`, les
groupings d'une signature sont additionnés en une seule ligne, la forme
ci-dessus. Avec `split=grouping`, la réponse gagne `"split": "grouping"`,
chaque ligne qui a un grouping porte un champ `grouping` (omis pour la
ligne sans grouping), les lignes viennent par ordre croissant (jour,
signature, grouping), et `next_after_grouping` accompagne `next_after`,
le grouping de la ligne du curseur (`""` pour la ligne sans grouping).
Renvoyez les deux en `after` et `after_grouping` : une frontière de page
entre deux groupings d'une même signature ne saute ni ne répète aucune
ligne. `below_threshold_passes` reste par signature, sur sa ligne sans
grouping. `[daemon.detections] max_signatures_per_day` plafonne les
lignes, une ligne étant une signature dans un grouping : une flotte aux
groupings nombreux demande un plafond plus haut. Au-delà, une détection
dans un nouveau grouping d'une signature qui a déjà une ligne ce jour-là
compte sur la ligne sans grouping de cette signature, et seule une
signature sans ligne ce jour-là va dans l'overflow. Un grouping de plus de
1024 octets ou contenant un caractère de contrôle compte sur la ligne
sans grouping de la signature.

Chaque objet de `days` :

| Champ                   | Type    | Description                                                                                  |
|-------------------------|---------|----------------------------------------------------------------------------------------------|
| `day`                   | number  | Le jour epoch UTC                                                                            |
| `sealed`                | boolean | Le jour est terminé et ses comptes ne bougent plus                                           |
| `gap`                   | boolean | Le daemon n'a pas tourné toute la journée, les comptes sont donc une borne basse             |
| `overflow_detections`   | number  | Détections comptées sans leur signature, voir plus bas                                       |
| `overflow_extra_io_ops` | number  | I/O évitables de ces détections, absent quand le scoring green est coupé                     |
| `shed_traces`           | number  | Traces délestées par l'analyse ce jour-là, jamais analysées                                  |
| `ingest_rejected`       | number  | Requêtes OTLP refusées à l'ingestion ce jour-là, file pleine ou pression mémoire             |
| `sampling_rate`         | number  | `[daemon] sampling_rate` : les comptes couvrent cette part des traces                        |
| `thresholds`            | object  | Les seuils appliqués par le daemon, constants pour un `ledger_id`, voir plus bas             |
| `avoidable_gco2`        | number  | CO₂ évitable des lots analysés du jour, en gCO₂eq : l'estimation opérationnelle de `green_summary.co2.avoidable.mid`. Absent quand le scoring green est coupé, qu'aucun lot n'a résolu de région ou qu'aucun lot ne l'a apporté |
| `avoidable_gco2_low`    | number  | La borne basse de la fourchette dérivée de la même estimation (`green_summary.co2.avoidable.low`), pas un minimum prouvé |
| `avoidable_gco2_high`   | number  | La borne haute de la même fourchette (`green_summary.co2.avoidable.high`), sommée sur les lots du jour comme les deux autres. Absente avec elles |
| `avoidable_io_ops`      | number  | I/O évitables des mêmes lots, dédupliquées par lot comme `green_summary.avoidable_io_ops` |
| `total_io_ops`          | number  | I/O totales des mêmes lots (`green_summary.total_io_ops`). `avoidable_io_ops / total_io_ops` est le ratio de gaspillage du jour, qui ne bouge pas avec le trafic comme un volume absolu |
| `energy_models`         | array   | Les étiquettes de modèle d'énergie des lots du jour (`green_summary.co2.energy_models` : `io_proxy_v1`, `io_proxy_v2`, `io_proxy_v3`, `io_proxy_v3+cal`, `alumet_rapl`, `scaphandre_rapl`, `kepler_ebpf`, `redfish_bmc`, `cloud_specpower`), triées et sans doublon. Une nouvelle étiquette au milieu d'une tendance marque un changement de méthode. Absent tant qu'aucun lot n'a apporté de carbone |
| `traces_analyzed`       | number  | Traces que l'analyse a scorées ce jour-là, après échantillonnage, qu'un lot ait apporté du carbone ou non. Toujours présent, `0` un jour sans trace. Diviser les chiffres du jour par lui normalise une tendance par le trafic |
| `traces_by_service`     | object  | Traces dans lesquelles chaque service apparaît ce jour-là, sous la forme `{"service": nombre}`, un service étant compté une fois par trace. Un jour garde au plus 256 noms de service, moins que les métriques, pour qu'un objet de jour reste petit, et les traces des suivants s'additionnent sous la clé `_other`, comme celles d'un nom vide, de plus de 256 octets ou portant un caractère de contrôle. Absent tant qu'il est vide |

Les cinq champs carbone sont présents ensemble ou absents ensemble.
Leur rapport, `avoidable_gco2 / avoidable_io_ops`, donne les grammes par
opération d'I/O évitable du jour, en moyenne sur toutes les opérations
évitables : une opération dont la span n'a résolu aucune région ne porte
pas de carbone applicatif dans `avoidable_gco2`, et un jour qui en compte
lit donc moins par opération. Appliqué au `extra_io_ops` d'une
signature, il ne donne qu'un ordre de grandeur, puisque `extra_io_ops`
n'est pas dédupliqué entre findings comme le `avoidable_io_ops` d'un
lot. Comme les compteurs, les cinq sommes et `traces_analyzed`
couvrent la part `sampling_rate` des traces : les rapports valent tels
quels, un chiffre absolu se divise par `sampling_rate`.

Les clés de `thresholds`, leur réglage `[detection]` et quand un
passage compte comme en dessous :

| Clé                         | Réglage                                | En dessous                                               |
|-----------------------------|----------------------------------------|----------------------------------------------------------|
| `slow_query_threshold_ms`   | `slow_query_threshold_ms`              | Au plus ce nombre de ms                                  |
| `slow_http_threshold_ms`    | `slow_query_threshold_ms`              | Au plus ce nombre de ms                                  |
| `max_fanout`                | `max_fanout`                           | Au plus ce nombre d'enfants                              |
| `chatty_threshold`          | `chatty_service_min_calls`             | Au plus ce nombre d'appels                               |
| `pool_saturation_threshold` | `pool_saturation_concurrent_threshold` | Moins que ce nombre de requêtes concurrentes             |
| `serialized_min_calls`      | `serialized_min_sequential`            | Une chaîne plus courte que ce nombre                     |
| `n_plus_one_threshold`      | `n_plus_one_min_occurrences`           | Non surveillé, voir plus bas                             |
| `n_plus_one_window_ms`      | `window_duration_ms`                   | Pas un seuil, voir plus bas                              |

Le moteur n'a qu'un réglage de lenteur, les deux clés lentes le portent
donc, et `slow_messaging` se compare à `slow_query_threshold_ms`. Les
détecteurs de redondance signalent dès 2 occurrences, une valeur fixe,
et n'ont donc pas de clé. Le N+1 n'est pas un type surveillé, aucun
passage n'est donc compté sous `n_plus_one_threshold`.
`n_plus_one_window_ms` est la plus longue pause admise entre deux
occurrences N+1 consécutives, pas un seuil. Un changement
de l'une ou l'autre clé N+1 entre deux jours d'une tendance signifie
que les détections de ces jours ont été mesurées sous des réglages
différents. L'inverse ne vaut pas pour la mise à jour où la fenêtre
s'est mise à borner les pauses : la clé a gardé son nom et sa valeur,
si bien qu'une tendance à cheval sur cette version peut faire un saut
sans qu'aucune des deux clés change, car les boucles N+1 plus longues
que la fenêtre commencent à compter et remplacent certaines détections
de redondance.

Une détection va dans le débordement de son jour quand sa signature est
nouvelle au-delà de `[daemon.detections] max_signatures_per_day`, dépasse
1024 octets ou porte un caractère de contrôle. Les pertes vues par le
tick qui passe minuit sont comptées sur les deux jours, puisqu'elles
peuvent appartenir à l'un comme à l'autre.

L'objet d'un jour arrive sur la page qui porte la dernière ligne
`counts` de ce jour, ou, pour un jour sans ligne, sur la page dont le
parcours le dépasse. Les comptes d'un jour ne sont définitifs que si ce
jour est inférieur ou égal au `sealed_through` lu sur la première page
de votre parcours. Un jour que le registre scelle pendant votre parcours
peut gagner des lignes derrière votre curseur, et un jour plus récent,
aujourd'hui compris, change encore : relisez-les au parcours suivant.

**Exemple :** deux jours de trois signatures, lus deux lignes à la fois.

```bash
curl -sS -G http://127.0.0.1:4318/api/detections --data-urlencode limit=2
```

```json
{
  "ledger_id": "6f1c2a9e-3b4d-4e8f-9a7b-1c2d3e4f5a6b",
  "started_ms": 1793092440000,
  "current_day": 20754,
  "oldest_day": 20753,
  "sealed_through": 20753,
  "counts": [
    {"day": 20753, "signature": "n_plus_one_sql:order-svc:_api_v1_orders:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "detections": 14, "extra_io_ops": 52},
    {"day": 20753, "signature": "redundant_sql:order-svc:_api_v1_orders:cccccccccccccccccccccccccccccccc", "detections": 3, "extra_io_ops": 6}
  ],
  "days": [],
  "next_after": "20753:redundant_sql:order-svc:_api_v1_orders:cccccccccccccccccccccccccccccccc"
}
```

Découpé par grouping, chaque ligne nomme son grouping et le curseur le porte :

```bash
curl -sS -G http://127.0.0.1:4318/api/detections --data-urlencode split=grouping \
  --data-urlencode limit=1
```

```json
{
  "split": "grouping",
  "counts": [
    {"day": 20753, "signature": "n_plus_one_sql:order-svc:_api_v1_orders:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "grouping": "prod-eu", "detections": 9, "extra_io_ops": 33}
  ],
  "next_after": "20753:n_plus_one_sql:order-svc:_api_v1_orders:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
  "next_after_grouping": "prod-eu"
}
```

Les autres champs sont ceux de la page non découpée. La page suivante
renvoie `after` et `after_grouping`.

La deuxième page renvoie ce curseur, encodé en pourcent par `curl` :

```bash
curl -sS -G http://127.0.0.1:4318/api/detections --data-urlencode limit=2 \
  --data-urlencode "after=20753:redundant_sql:order-svc:_api_v1_orders:cccccccccccccccccccccccccccccccc"
```

```json
{
  "ledger_id": "6f1c2a9e-3b4d-4e8f-9a7b-1c2d3e4f5a6b",
  "started_ms": 1793092440000,
  "current_day": 20754,
  "oldest_day": 20753,
  "sealed_through": 20753,
  "counts": [
    {"day": 20753, "signature": "slow_sql:billing-svc:GET__invoices:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb", "detections": 2, "extra_io_ops": 0},
    {"day": 20754, "signature": "n_plus_one_sql:order-svc:_api_v1_orders:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "detections": 9, "extra_io_ops": 31}
  ],
  "days": [
    {
      "day": 20753,
      "sealed": true,
      "gap": true,
      "overflow_detections": 0,
      "overflow_extra_io_ops": 0,
      "shed_traces": 0,
      "ingest_rejected": 0,
      "sampling_rate": 1.0,
      "thresholds": {"slow_query_threshold_ms": 500, "slow_http_threshold_ms": 500, "max_fanout": 20, "chatty_threshold": 15, "pool_saturation_threshold": 10, "serialized_min_calls": 3, "n_plus_one_threshold": 5, "n_plus_one_window_ms": 500},
      "avoidable_gco2": 0.0042,
      "avoidable_gco2_low": 0.0021,
      "avoidable_gco2_high": 0.0105,
      "avoidable_io_ops": 55,
      "total_io_ops": 610,
      "energy_models": ["io_proxy_v3"],
      "traces_analyzed": 1840,
      "traces_by_service": {"billing-svc": 610, "order-svc": 1230}
    }
  ],
  "next_after": "20754:n_plus_one_sql:order-svc:_api_v1_orders:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
}
```

La troisième page clôt le parcours, `next_after` vaut `null` :

```json
{
  "ledger_id": "6f1c2a9e-3b4d-4e8f-9a7b-1c2d3e4f5a6b",
  "started_ms": 1793092440000,
  "current_day": 20754,
  "oldest_day": 20753,
  "sealed_through": 20753,
  "counts": [
    {"day": 20754, "signature": "redundant_sql:order-svc:_api_v1_orders:cccccccccccccccccccccccccccccccc", "detections": 1, "extra_io_ops": 2},
    {"day": 20754, "signature": "slow_sql:billing-svc:GET__invoices:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb", "detections": 5, "extra_io_ops": 0, "below_threshold_passes": 212}
  ],
  "days": [
    {
      "day": 20754,
      "sealed": false,
      "gap": false,
      "overflow_detections": 0,
      "overflow_extra_io_ops": 0,
      "shed_traces": 0,
      "ingest_rejected": 0,
      "sampling_rate": 1.0,
      "thresholds": {"slow_query_threshold_ms": 500, "slow_http_threshold_ms": 500, "max_fanout": 20, "chatty_threshold": 15, "pool_saturation_threshold": 10, "serialized_min_calls": 3, "n_plus_one_threshold": 5, "n_plus_one_window_ms": 500},
      "avoidable_gco2": 0.0025,
      "avoidable_gco2_low": 0.0012,
      "avoidable_gco2_high": 0.0062,
      "avoidable_io_ops": 31,
      "total_io_ops": 402,
      "energy_models": ["io_proxy_v3"],
      "traces_analyzed": 960,
      "traces_by_service": {"billing-svc": 310, "order-svc": 650}
    }
  ],
  "next_after": null
}
```

### Interop TOML et JSONL

Le daemon lit `.perf-sentinel-acknowledgments.toml` (chemin
configurable via `[daemon.ack] toml_path`) au démarrage et unit ses
entrées à celles du store JSONL au moment de la requête. Le TOML
l'emporte en cas de conflit : quand une signature est acquittée dans
les deux, la réponse porte la métadonnée TOML (`source: "toml"`). Cela
garde la baseline CI immuable côté daemon, donc un SRE ne peut pas
écraser par accident ce que l'équipe a validé en revue de PR.

| Source | Persistance             | Audit                     | Mutable au runtime |
|--------|-------------------------|---------------------------|--------------------|
| TOML   | Fichier du repo         | `git log`                 | Non (PR-only)      |
| Daemon | `acks.jsonl` sur disque | JSONL append + compaction | Oui (POST/DELETE)  |

### Changement de comportement en 0.5.20 : filtre par défaut sur `/api/findings`

`GET /api/findings` (et les filtres `?service=` / `?type=` /
`?severity=`) omettent désormais les findings acquittés par défaut.
Passer `?include_acked=true` pour restaurer le comportement
pré-0.5.20. Le défaut opt-in reprend la sémantique CLI 0.5.17
`--acknowledgments` : un opérateur regardant "qu'est-ce qui est cassé
maintenant" ne devrait pas être noyé par des entrées que l'équipe a
déjà triées.

Les endpoints `/api/findings/{trace_id}` et `/api/export/report`
gardent leur forme précédente parce que les vues par trace et de rapport
complet servent au diagnostic et peuvent avoir besoin de remonter les
findings acquittés même dans le chemin par défaut.

## Réponses d'erreur

| Condition                                         | Statut | Corps                                                                                                   |
|---------------------------------------------------|--------|---------------------------------------------------------------------------------------------------------|
| `trace_id` inconnu sur `/api/findings/{trace_id}` | 200    | `[]`                                                                                                    |
| `trace_id` inconnu sur `/api/explain/{trace_id}`  | 200    | `{"error": "trace not found in daemon memory"}`                                                         |
| Corrélations désactivées ou corrélateur inactif   | 200    | `[]`                                                                                                    |
| `/api/export/report` sur daemon cold-start        | 200    | enveloppe Report vide avec `warnings: ["daemon has not yet processed any events"]` (avant 0.5.16 : 503) |
| Paramètre de requête malformé (ex. `limit=abc`)   | 400    | erreur en texte brut générée par axum                                                                   |
| `limit` à 0 ou au-delà de 5000 sur `/api/detections` | 400 | `{"error": "limit must be between 1 and 5000"}`                                                      |
| `after` autre que `<jour>:<signature>` sur `/api/detections` | 400 | `{"error": "after must be <day>:<signature>"}`                                               |
| `split` autre que `grouping` sur `/api/detections` | 400 | `{"error": "split must be grouping"}`                                                                  |
| `/api/detections` avec `[daemon.detections] enabled = false` | 503 | `{"error": "detection ledger disabled"}`                                                     |
| 8 réponses de `/api/findings`, `/api/detections`, `/api/correlations` ou `/api/export/report` encore en lecture | 503 | `{"error": "too many large reads in flight, retry shortly"}` |
| Chemin inconnu (ex. `/api/does-not-exist`)        | 404    | corps vide                                                                                              |
| `Host` hors de la liste autorisée (toute route)   | 421    | `{"error": "unknown Host, add it to [daemon] allowed_hosts"}`                                           |
| Clé absente ou fausse sur une route gardée         | 401    | `{"error": "missing or invalid X-API-Key or Authorization: Bearer"}`                                    |
| Méthode autre que GET                             | 405    | erreur en texte brut générée par axum                                                                   |

Hors le `503` sur un registre de détections désactivé ou sur un pool de
lectures lourdes plein, l'API n'émet pas de 5xx en fonctionnement normal. Un crash du processus
retourne ce que la pile TCP émet (connection reset).

## Cas d'usage

### Alerting Prometheus sur les findings critiques

Faites tourner un Prometheus Blackbox exporter qui scrape
`/api/findings?severity=critical&limit=1` et alerte quand le tableau de
réponse est non-vide. Exemple de règle AlertManager sur le compteur
`perf_sentinel_findings_total` :

```yaml
groups:
  - name: perf-sentinel
    rules:
      - alert: PerfSentinelCriticalFinding
        # La seconde moitié attrape une série neuve : elle commence à 1, pas à 0,
        # donc increase() seul rate son premier finding.
        expr: |
          sum(increase(perf_sentinel_findings_total{severity="critical"}[10m])) > 0
          or
          sum(perf_sentinel_findings_total{severity="critical"}
            unless perf_sentinel_findings_total{severity="critical"} offset 10m) > 0
        for: 2m
        labels:
          severity: page
        annotations:
          summary: "perf-sentinel detected a critical performance anti-pattern"
          description: |
            At least one new critical finding in the last 10 minutes.
            Query `/api/findings?severity=critical` on the daemon for details.
```

L'endpoint Prometheus intégré à `/metrics` expose déjà
`perf_sentinel_findings_total{type,severity,service,grouping}` comme compteur,
donc vous n'avez pas besoin de l'API de requêtage pour compter les alertes.
Ne comparez jamais le compteur brut à 0 : il ne fait que monter, donc l'alerte
resterait déclenchée jusqu'au redémarrage du daemon.
Enveloppez-le dans `sum()` comme ci-dessus : depuis 0.18.0 le compteur
porte un label `service` et depuis 0.19.0 un label `grouping`, et une
alerte non agrégée se déclenche une fois par paire.
Utilisez l'API de requêtage pour récupérer le payload (template,
trace ID, suggestion) que le handler d'alerte inclut dans la
notification.

### Dashboard Grafana personnalisé via le datasource JSON

Installez le plugin Grafana JSON API datasource, pointez-le vers le
daemon et construisez des tableaux par service. Exemple de requête de
panneau qui retourne les 20 findings les plus récents pour `order-svc` :

```
URL:     http://perf-sentinel.internal:4318/api/findings
Method:  GET
Params:  service=order-svc
         limit=20
Fields:  $.finding.type,
         $.finding.severity,
         $.finding.pattern.template,
         $.finding.pattern.occurrences,
         $.finding.source_endpoint,
         $.stored_at_ms
```

Couplez cela avec l'endpoint Prometheus `/metrics` déjà exposé par le
daemon pour les tendances en séries temporelles et utilisez l'API de requêtage
pour la liste de findings concrets sur lesquels l'utilisateur peut
cliquer.

### Runbook SRE : page sur scraper bloqué

Si votre daemon a un scraper opt-in configuré (`[green.scaphandre]`,
`[green.cloud]`, `[green.electricity_maps]`, `[pg_stat]`), une stagnation
de la croissance de `active_traces` ou de `stored_findings` est un signal
fort que l'ingestion est bloquée. Extrait bash à intégrer dans un
runbook on-call :

```bash
#!/usr/bin/env bash
set -euo pipefail

DAEMON="${DAEMON:-http://127.0.0.1:4318}"
response=$(curl -sSf --max-time 3 "${DAEMON}/api/status")
uptime=$(echo "$response" | jq -r '.uptime_seconds')
traces=$(echo "$response" | jq -r '.active_traces')
findings=$(echo "$response" | jq -r '.stored_findings')

if [ "$uptime" -gt 300 ] && [ "$traces" -eq 0 ] && [ "$findings" -eq 0 ]; then
  echo "perf-sentinel daemon has been idle for ${uptime}s with no traces or findings"
  echo "Check ingestion path: OTLP endpoint, collector config, Java agent env vars"
  exit 1
fi
```

Branchez ceci à PagerDuty ou OpsGenie via l'outil d'escalade on-call de
votre choix.

## Contrat de stabilité

L'API de requêtage porte une promesse de stabilité à partir de v0.4.1.

**Ce qui est stable :**

- Tous les chemins listés dans
  [Vue d'ensemble des endpoints](#vue-densemble-des-endpoints).
- Tous les champs listés dans les sections d'endpoints ci-dessus. Les
  noms et formes de champs ne seront pas renommés, retirés ou retypés
  dans une release mineure.
- Les valeurs d'enum (`finding.type`, `finding.severity`,
  `finding.confidence`, `io_intensity_band`, etc.) : les variantes
  existantes restent. De nouvelles variantes peuvent être ajoutées dans
  les releases mineures. Les clients doivent tolérer les valeurs d'enum
  inconnues sans planter.
- Le comportement des réponses d'erreur dans
  [Réponses d'erreur](#réponses-derreur).

**Ce qui peut changer dans une release mineure :**

- De nouveaux champs optionnels peuvent être ajoutés à n'importe quel
  objet JSON.
- De nouvelles variantes d'enum peuvent être ajoutées.
- De nouveaux endpoints sous `/api/...` peuvent être introduits.
- Les valeurs par défaut (ex. `limit=100`) peuvent être ajustées si le
  profilage montre un meilleur défaut, mais le plafond strict (`1000`) ne
  se réduira pas.

**Ce qui requiert une release majeure :**

- Retirer ou renommer un champ.
- Retyper un champ (ex. transformer un number en string).
- Réduire le plafond strict sur `/api/findings?limit=`.
- Changer la surface d'authentification (le contrat actuel est non
  authentifié, loopback-only par défaut).

**Guide pour les clients :**

- Toujours tolérer les champs inconnus dans les objets JSON.
- Ne jamais parser les variantes d'enum de manière exhaustive sans
  branche de repli.
- Épingler la version du daemon dans vos manifestes CI/CD et lire le
  `CHANGELOG.md` avant de monter de version.

## Voir aussi

- [`docs/FR/INTEGRATION-FR.md`](./INTEGRATION-FR.md) pour la topologie
  de déploiement globale.
- [`docs/FR/CONFIGURATION-FR.md`](./CONFIGURATION-FR.md) pour les
  réglages `[daemon]` et `[daemon.correlation]`.
- [`docs/FR/design/06-INGESTION-AND-DAEMON-FR.md`](./design/06-INGESTION-AND-DAEMON-FR.md)
  pour le design interne du daemon.
