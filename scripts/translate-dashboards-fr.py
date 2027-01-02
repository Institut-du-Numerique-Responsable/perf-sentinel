#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""Generate the French variants of the two example Grafana dashboards.

examples/FR/grafana-dashboard-FR.json and examples/FR/grafana-findings-dashboard-FR.json
are examples/grafana-dashboard.json and examples/grafana-findings-dashboard.json
with every visible string translated: titles, descriptions, variable labels,
prose legends, value mappings and column headers. Queries, layout, units,
thresholds, colors, uid and version stay those of the English file, so the two
can only differ in wording. Edit the English file, then regenerate:

    python3 scripts/translate-dashboards-fr.py           # write examples/FR/
    python3 scripts/translate-dashboards-fr.py --check   # fail if examples/FR/ is stale

Both modes fail when the English file holds a string the table below does not
know (a new panel, a reworded description): add the entry rather than forcing
it through. Stdlib only.

PromQL, metric and label names, and snake_case legends stay in English on
purpose. So do shed_batches/s, archive_drops/s and pair_evictions/s: a
fieldConfig override on the headroom panel matches those three byName, and
renaming one moves its series to the left percent axis with no error anywhere.
The checks at the bottom of this file exist for exactly that.
"""

import io
import json
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
EXAMPLES = os.path.join(ROOT, "examples")


TABLE = []       # Prometheus dashboard, grafana-dashboard.json
FINDINGS = []    # query API dashboard, grafana-findings-dashboard.json


def t(field, en, fr):
    TABLE.append((field, en, fr))


def f(field, en, fr):
    FINDINGS.append((field, en, fr))


t("title", "I/O ops rate by service", "Débit d'opérations I/O par service")
t("title", "Slow span duration p95 by kind", "p95 de durée des spans lents par nature")
t("title", "Top 10 finding types by severity", "Top 10 des types de findings par sévérité")
t("title", "Slow span duration distribution", "Distribution des durées de spans lents")
t("title", "I/O waste ratio", "Ratio d'I/O gaspillées")
t("title", "Critical findings", "Findings critiques")
t("title", "Findings distribution by type", "Répartition des findings par type")
t("title", "Total findings (cumulative)", "Total des findings (cumulé)")
t("title", "Ingested I/O ops (cumulative)", "Opérations I/O ingérées (cumulé)")
t("title", "Avoidable I/O ops rate", "Débit d'opérations I/O évitables")
t("title", "Findings detail by type and severity", "Détail des findings par type et sévérité")
t("title", "Daemon health (global)", "Santé du daemon (global)")
t("title", "Daemon health", "Santé du daemon")
t("title", "Traces analyzed (cumulative)", "Traces analysées (cumulé)")
t("title", "Active traces", "Traces actives")
t("title", "Events processed rate", "Débit d'événements traités")
t("title", "Energy ingestion freshness", "Fraîcheur des relevés d'énergie")
t("title", "Runtime headroom and shedding", "Marge d'exécution et délestage")
t("title", "OTLP span intake (received vs filtered)", "Admission des spans OTLP (reçus vs filtrés)")
t("title", "Report exports rate", "Débit d'exports de rapport")
t("title", "Average power", "Puissance moyenne")
t("title", "Carbon per hour (gCO₂e/h)", "Carbone par heure (gCO₂e/h)")
t("title", "Energy over the selected range", "Énergie sur la plage choisie")
t("title", "Carbon over the selected range (CO₂e)", "Carbone sur la plage choisie (CO₂e)")

# --- template variable labels ---
t("label", "Daemon namespace", "Namespace du daemon")

# --- panel and variable descriptions ---

t("description",
  "Electricity your services used for their queries and calls over the selected period. Databases and brokers only count if you declared their hosts.\n\n`avoidable` is the share caused by N+1 and redundant calls. It does not promise an equal saving.\n\nAll these figures are orders of magnitude: without power measurements, they can be off by about ten times either way.",
  "Électricité consommée par vos services pour leurs requêtes et leurs appels sur la période choisie. Les bases de données et les brokers ne comptent que si vous avez déclaré leurs hôtes.\n\n`évitable` est la part due aux appels N+1 et redondants. Ce n'est pas une promesse d'économie équivalente.\n\nTous ces chiffres sont des ordres de grandeur : sans mesure de puissance, l'écart peut aller jusqu'à environ dix fois, dans un sens ou dans l'autre.")

t("description",
  "CO₂e emitted by your services' queries and calls over the selected period, server manufacturing and network excluded. Databases and brokers only count if you declared their hosts.\n\n`avoidable` is the share caused by N+1 and redundant calls. It does not promise an equal saving.\n\nAll these figures are orders of magnitude: without power measurements, they can be off by about ten times either way.",
  "CO₂e émis par les requêtes et les appels de vos services sur la période choisie, hors fabrication des serveurs et réseau. Les bases de données et les brokers ne comptent que si vous avez déclaré leurs hôtes.\n\n`évitable` est la part due aux appels N+1 et redondants. Ce n'est pas une promesse d'économie équivalente.\n\nTous ces chiffres sont des ordres de grandeur : sans mesure de puissance, l'écart peut aller jusqu'à environ dix fois, dans un sens ou dans l'autre.")
t("description",
  "Prometheus that collects the daemon's metrics.",
  "Prometheus qui collecte les métriques du daemon.")

t("description",
  "Database queries and outgoing HTTP calls per second, for each service, whether useful or not.\n\nA busy service that also has findings is the best place to start.",
  "Requêtes en base et appels HTTP sortants par seconde, pour chaque service, utiles ou non.\n\nUn service très actif qui a aussi des findings est le meilleur endroit où commencer.")

t("description",
  "95% of slow operations take less than this, for SQL, HTTP and messaging.\n\nOnly operations past the slow threshold count (500 ms by default), so this is not your overall response time.",
  "95 % des opérations lentes durent moins que cette valeur, pour le SQL, le HTTP et la messagerie.\n\nSeules les opérations au-delà du seuil de lenteur comptent (500 ms par défaut) : ce n'est donc pas votre temps de réponse global.")

t("description",
  "The most frequent problems over the selected period. A finding is one detected inefficiency, for example a query repeated for every row instead of being sent once.\n\nA rise often follows a deployment or new traffic.",
  "Les problèmes les plus fréquents sur la période choisie. Un finding est une inefficacité détectée, par exemple une requête répétée pour chaque ligne au lieu d'être envoyée une seule fois.\n\nUne hausse suit souvent un déploiement ou un nouveau trafic.")

t("description",
  "How long slow operations take, over time. The more a cell stands out, the more operations took that long.\n\nIf those cells move up, slow operations are getting slower.",
  "Durée des opérations lentes au fil du temps. Plus une case ressort, plus il y a d'opérations de cette durée.\n\nSi ces cases montent, les opérations lentes ralentissent encore.")



t("description",
  "Which types of problem make up your findings over the selected period.\n\nWhen one type dominates, the cause is often a single framework or query habit.",
  "Les types de problèmes qui composent vos findings sur la période choisie.\n\nQuand un type domine, la cause est souvent un seul framework ou une même façon d'écrire les requêtes.")

t("description",
  "Findings since the daemon started, for the selected services.",
  "Findings depuis le démarrage du daemon, pour les services choisis.")


t("description",
  "Queries and calls per second you could avoid, from N+1 and redundant patterns. A fix shows here soon after it is deployed.\n\nA rise while findings stay flat means a known problem repeats more.",
  "Requêtes et appels évitables par seconde, dus aux N+1 et aux appels redondants. L'effet d'un correctif se voit ici peu après son déploiement.\n\nUne hausse alors que les findings restent stables signifie qu'un problème connu se répète davantage.")

t("description",
  "Findings over the selected period, as a table by type and severity. Handy to copy into a ticket.",
  "Findings de la période choisie, en tableau par type et par sévérité. Pratique à copier dans un ticket.")

t("description",
  "Whether Prometheus can reach the daemon. If not, the daemon is down or its scrape is misconfigured.",
  "Indique si Prometheus arrive à joindre le daemon. Sinon, le daemon est arrêté ou son scrape est mal configuré.")

t("description",
  "Traces fully analysed since the daemon started. A trace is the full path of one request through your services.",
  "Traces entièrement analysées depuis le démarrage du daemon. Une trace est le parcours complet d'une requête dans vos services.")

t("description",
  "Traces kept in memory until they are complete, about 30 seconds by default.\n\nA steady level is normal. If it keeps rising, the daemon is close to its limit and will drop the oldest traces.",
  "Traces gardées en mémoire le temps qu'elles se terminent, environ 30 secondes par défaut.\n\nUn niveau stable est normal. S'il monte sans cesse, le daemon approche de sa limite et abandonnera les traces les plus anciennes.")

t("description",
  "Queries, calls and messages analysed per second. The curve follows incoming data about 30 to 45 seconds later.\n\nIf it falls to zero while data still comes in, the analysis has stopped.",
  "Requêtes, appels et messages analysés par seconde. La courbe suit l'arrivée des données avec 30 à 45 secondes de retard.\n\nSi elle tombe à zéro alors que des données arrivent encore, l'analyse s'est arrêtée.")

t("description",
  "Time since each power source last gave a measurement. Zero is ideal.\n\nWhen it keeps growing, the carbon figures fall back to an estimate.",
  "Temps écoulé depuis la dernière mesure de chaque source de puissance. Zéro est l'idéal.\n\nQuand il ne cesse de grandir, les chiffres de carbone reposent à nouveau sur une estimation.")



t("description",
  "How often a report is downloaded from the daemon, by a person or by your CI.",
  "Fréquence à laquelle un rapport est téléchargé depuis le daemon, par une personne ou par votre CI.")

t("description",
  "Average power your services use for their queries and calls. Databases and brokers only count if you declared their hosts.\n\n`avoidable` is the share caused by N+1 and redundant calls. It does not promise an equal saving.\n\nAll these figures are orders of magnitude: without power measurements, they can be off by about ten times either way.",
  "Puissance moyenne que vos services consomment pour leurs requêtes et leurs appels. Les bases de données et les brokers ne comptent que si vous avez déclaré leurs hôtes.\n\n`évitable` est la part due aux appels N+1 et redondants. Ce n'est pas une promesse d'économie équivalente.\n\nTous ces chiffres sont des ordres de grandeur : sans mesure de puissance, l'écart peut aller jusqu'à environ dix fois, dans un sens ou dans l'autre.")





# --- text shown when a panel has no series ---
t("noValue",
  "No measured-energy backend configured. Carbon figures come from the built-in I/O proxy. See docs/ENERGY.md to plug in Alumet, Scaphandre, Kepler, Redfish or cloud SPECpower.",
  "Aucun backend de mesure d'énergie configuré. Les chiffres carbone viennent du proxy I/O interne. Voir docs/ENERGY.md pour brancher Alumet, Scaphandre, Kepler, Redfish ou le SPECpower cloud.")

# --- prose legends. snake_case legends and the three an override matches
# byName are deliberately absent from this table, see the module docstring ---
t("legendFormat", "received/s", "reçus/s")
t("legendFormat", "rejected/s {{reason}}", "rejetés/s {{reason}}")
t("legendFormat", "avoidable ops/s", "ops évitables/s")
t("legendFormat", "ingested ops", "ops ingérées")
t("legendFormat", "waste ratio", "ratio de gaspillage")
t("legendFormat", "events/s {{instance}}", "événements/s {{instance}}")
t("legendFormat", "power {{instance}}", "puissance {{instance}}")
t("legendFormat", "carbon {{instance}}", "carbone {{instance}}")
t("legendFormat", "avoidable power {{instance}}", "puissance évitable {{instance}}")
t("legendFormat", "avoidable carbon {{instance}}", "carbone évitable {{instance}}")
t("legendFormat", "avoidable", "évitable")

# --- 0.19.0: grouping label, and the panels added upstream after it ---
t("title", "Analysis (filtered by grouping and service)", "Analyse (filtrée par namespace des services et par service)")
t("title", "Findings rate by type", "Débit de findings par type")
t("title", "Ingest memory pressure", "Pression mémoire à l'ingestion")
t("title", "Daemon memory (RSS)", "Mémoire du daemon (RSS)")
t("title", "Energy scrape outcome", "Résultat des relevés d'énergie")
t("title", "Cardinality caps (overflow)", "Plafonds de cardinalité (débordement)")
t("title", "Hub export (pending and dropped)", "Export vers le Hub (en attente et perdus)")

# The variable, the label and the PromQL value stay `grouping`; only what a
# reader sees is translated.
t("label", "Grouping", "Namespace des services")

t("legendFormat", "filtered/s {{reason}}", "filtrés/s {{reason}}")
t("legendFormat", "pending {{instance}}", "en attente {{instance}}")
t("legendFormat", "ingest I/O ops, 1024 services (left out)", "ops I/O ingestion, 1024 services (écartés)")
t("legendFormat", "ingest I/O ops, 4096 pairs", "ops I/O ingestion, 4096 paires")
t("legendFormat", "analysis, 128 services", "analyse, 128 services")
t("legendFormat", "analysis, 512 pairs", "analyse, 512 paires")
t("legendFormat", "slow histogram, 64 services", "histogramme lents, 64 services")
t("legendFormat", "slow histogram, 256 pairs", "histogramme lents, 256 paires")
t("legendFormat", "detection ledger, per-day signatures", "registre de détections, signatures par jour")

t("title", "Detection ledger signatures", "Signatures du registre")
t("description",
  "Distinct problems in the daemon's daily history, counted once per day.\n\nIt rises as problems are discovered, then levels off. 0 can mean the history is turned off.",
  "Problèmes distincts dans l'historique quotidien du daemon, comptés une fois par jour.\n\nLe nombre monte à mesure que les problèmes sont découverts, puis se stabilise. 0 peut signifier que l'historique est désactivé.")

t("noValue",
  "No process metrics: the process collector is registered on Linux only.",
  "Aucune métrique de processus : le collecteur de processus n'est enregistré que sur Linux.")

t("noValue",
  "No measured-energy backend configured, or none scraped yet.",
  "Aucun backend de mesure d'énergie configuré, ou aucun relevé pour l'instant.")

t("description",
  "Share of queries and calls you could have avoided over the selected period: the repeats in N+1 and redundant patterns.\n\nSlow or chatty services do not count here, because their operations are still needed.",
  "Part des requêtes et des appels que vous auriez pu éviter sur la période choisie : les répétitions des N+1 et des appels redondants.\n\nLes opérations lentes et les services bavards ne comptent pas ici, car leurs opérations restent nécessaires.")

t("description",
  "Findings far past their detection threshold over the selected period. Fix these first, but they do not signal an outage.\n\n0 means none was found. With more than 128 services, check `_other` too.",
  "Findings très au-dessus de leur seuil de détection sur la période choisie. Corrigez-les en premier, mais ils ne signalent pas une panne.\n\n0 signifie qu'aucun n'a été trouvé. Au-delà de 128 services, regardez aussi `_other`.")

t("description",
  "Operations received since the daemon started, for the selected services.\n\nIf the count stops rising while your services are busy, the daemon no longer receives their data.",
  "Opérations reçues depuis le démarrage du daemon, pour les services choisis.\n\nSi le compte cesse de monter alors que vos services travaillent, le daemon ne reçoit plus leurs données.")

t("description",
  "Findings per second, by type. A step up or down often matches a deployment.\n\nIf your setup provides them, the diamonds on the curves open an example trace.",
  "Findings par seconde, par type. Une marche vers le haut ou vers le bas correspond souvent à un déploiement.\n\nSi votre installation les fournit, les losanges sur les courbes ouvrent une trace d'exemple.")

t("description",
  "Whether the daemon refuses data to stay within its memory limit. If it happens often, give it more memory.\n\nOK can also mean this protection is off, which is the default.",
  "Indique si le daemon refuse des données pour rester sous sa limite de mémoire. Si cela arrive souvent, donnez-lui plus de mémoire.\n\nOK peut aussi signifier que cette protection est désactivée, ce qui est le cas par défaut.")

t("description",
  "Memory used by each daemon. It should level off: use that level to set the memory limit.\n\nAlways empty on macOS and Windows.",
  "Mémoire utilisée par chaque daemon. Elle doit se stabiliser : partez de ce niveau pour fixer la limite de mémoire.\n\nToujours vide sous macOS et Windows.")

t("description",
  "Readings of each power source per second, successful or failed. If they fail, the carbon figures rely on an estimate.\n\nA success does not prove your services were found in the measurements.",
  "Lectures de chaque source de puissance par seconde, réussies ou en échec. En cas d'échec, les chiffres de carbone reposent sur une estimation.\n\nUne réussite ne prouve pas que vos services ont été trouvés dans les mesures.")

t("description",
  "Left: how full the daemon is. Plan for more room above 90% (red line).\n\nRight: what it had to drop, which should stay at zero. If analyses keep being dropped, add CPU or raise `analysis_queue_capacity`.",
  "À gauche : le remplissage du daemon. Prévoyez plus de marge au-delà de 90 % (ligne rouge).\n\nÀ droite : ce qu'il a dû abandonner, qui doit rester à zéro. Si des analyses sont abandonnées de façon durable, ajoutez du CPU ou augmentez `analysis_queue_capacity`.")

t("description",
  "New services, groups or problems past the daemon's tracking limits. Zero is normal.\n\nAbove zero, some are grouped under `_other` and lose their own line. The usual cause is service names that keep changing.",
  "Nouveaux services, groupes ou problèmes au-delà des limites de suivi du daemon. Zéro est normal.\n\nAu-dessus, certains sont regroupés sous `_other` et perdent leur propre ligne. La cause habituelle : des noms de service qui changent sans cesse.")

t("description",
  "Data received, set aside and refused, per second. Most `filtered` data is normal: it contains no query or call.\n\n`missing_db_statement` and `missing_http_url` point to incomplete instrumentation. `rejected` data may be lost.",
  "Données reçues, mises de côté et refusées, par seconde. L'essentiel des données filtrées est normal : elles ne contiennent ni requête ni appel.\n\n`missing_db_statement` et `missing_http_url` signalent une instrumentation incomplète. Les données rejetées peuvent être perdues.")

t("description",
  "Findings waiting to be sent to the Hub, and findings dropped before they got there.\n\nDropped should stay at zero, because those are never sent again. Both stay at zero if you do not use the Hub.",
  "Findings en attente d'envoi au Hub, et findings perdus avant d'y arriver.\n\nLes pertes doivent rester à zéro, car ces findings ne sont jamais renvoyés. Tout reste à zéro si vous n'utilisez pas le Hub.")

t("description",
  "Daemon to show when several share the same Prometheus. Pick one to keep staging apart from production.",
  "Daemon à afficher quand plusieurs partagent le même Prometheus. Choisissez-en un pour séparer la recette de la production.")

t("description",
  "Where the daemon itself runs. To filter the services it analyses, use Grouping.",
  "Là où tourne le daemon lui-même. Pour filtrer les services analysés, utilisez Namespace des services.")

t("description",
  "Group the analysed services belong to, usually their Kubernetes namespace. `_other` gathers the groups past the tracking limit. Services without a group only show with All.",
  "Groupe auquel appartiennent les services analysés, en général leur namespace Kubernetes. `_other` rassemble les groupes au-delà de la limite de suivi. Les services sans groupe n'apparaissent qu'avec All.")

t("description",
  "Service to look at. Only the Analysis section follows this filter: Daemon health always covers the whole daemon. `_other` gathers the services past the tracking limit.",
  "Service à examiner. Seule la section Analyse suit ce filtre : Santé du daemon couvre toujours le daemon entier. `_other` rassemble les services au-delà de la limite de suivi.")


# --- 0.20.0: service silence ---
t("title", "Service silence (time since last span)",
  "Silence des services (temps depuis le dernier span)")

t("description",
  "Time since the daemon last received anything from each service.\n\nA rising line means the service went quiet: crash, scale to zero, deployment, or simply no activity.",
  "Temps écoulé depuis les dernières données reçues de chaque service.\n\nUne ligne qui monte signifie que le service s'est tu : plantage, arrêt volontaire, déploiement ou simple absence d'activité.")


# --- findings dashboard (query API, through the Infinity plugin) ---
f("title", "Daemon status", "État du daemon")
f("title", "Daemon acknowledgments", "Acquittements du daemon")
f("title", "Energy backends", "Backends d'énergie")
f("label", "Max rows", "Lignes max")
f("label", "Include acked", "Inclure les acquittés")

f("description",
  "Every problem found, with its operation and endpoint, read straight from the daemon.\n\nAnyone who can open this dashboard sees your SQL templates and endpoint names: restrict access to its folder. Correlations and Incidents need their option turned on in the daemon.",
  "Chaque problème détecté, avec son opération et son endpoint, lu directement dans le daemon.\n\nToute personne qui ouvre ce dashboard voit vos modèles SQL et vos noms d'endpoints : limitez l'accès à son dossier. Corrélations et Incidents demandent d'activer leur option dans le daemon.")

f("description",
  "Infinity datasource that reads the daemon. See examples/grafana-infinity-datasource.yaml.",
  "Source de données Infinity qui lit le daemon. Voir examples/grafana-infinity-datasource.yaml.")

f("description",
  "Number of problems per page, 1000 at most. Skip rows shows the next page.",
  "Nombre de problèmes par page, 1000 au plus. Lignes à sauter affiche la page suivante.")

f("description",
  "Acknowledged problems are hidden by default. Choose true to show them.",
  "Les problèmes acquittés sont masqués par défaut. Choisissez true pour les afficher.")

f("description",
  "Version, uptime and load of the daemon, each load figure followed by its limit.\n\nA short uptime means it restarted, which can also clear the acknowledgments.",
  "Version, durée de fonctionnement et charge du daemon, chaque charge étant suivie de sa limite.\n\nUne durée courte signifie qu'il a redémarré, ce qui peut aussi effacer les acquittements.")

f("description",
  "One row per distinct problem. Start with the highest Est. impact: the number of operations you could have avoided.\n\nSuggestion says how to fix it. Code says where, when your instrumentation sends it. Retained falls over time, so use Detections today for volumes.",
  "Une ligne par problème distinct. Commencez par l'Impact est. le plus élevé : le nombre d'opérations que vous auriez pu éviter.\n\nSuggestion dit comment corriger. Code dit où, quand votre instrumentation l'envoie. Retenues baisse avec le temps : pour les volumes, regardez Détections du jour.")

f("label", "Skip rows", "Lignes à sauter")
f("label", "Finding type", "Type de finding")

f("description",
  "Type of problem to show.",
  "Type de problème à afficher.")

# Options of the Finding type picker, in Grafana's "label : value" form.
f("query",
  "N+1 SQL : n_plus_one_sql,N+1 HTTP : n_plus_one_http,N+1 messaging : n_plus_one_messaging,Redundant SQL : redundant_sql,Redundant HTTP : redundant_http,Slow SQL : slow_sql,Slow HTTP : slow_http,Slow messaging : slow_messaging,Excessive fanout : excessive_fanout,Chatty service : chatty_service,Pool saturation : pool_saturation,Serialized calls : serialized_calls",
  "N+1 SQL : n_plus_one_sql,N+1 HTTP : n_plus_one_http,N+1 messaging : n_plus_one_messaging,SQL redondant : redundant_sql,HTTP redondant : redundant_http,SQL lent : slow_sql,HTTP lent : slow_http,Messaging lent : slow_messaging,Fanout excessif : excessive_fanout,Service bavard : chatty_service,Saturation de pool : pool_saturation,Appels sérialisés : serialized_calls")

f("description",
  "Prometheus that collects the daemon's metrics. It only fills the Grouping and Service lists.",
  "Prometheus qui collecte les métriques du daemon. Il remplit seulement les listes Namespace des services et Service.")

f("description",
  "Group the analysed services belong to, usually their Kubernetes namespace. Choosing `_other` gives an empty table.",
  "Groupe auquel appartiennent les services analysés, en général leur namespace Kubernetes. Choisir `_other` donne un tableau vide.")

f("description",
  "Service to look at. This list ignores Grouping, so a service from another group gives an empty table.",
  "Service à examiner. Cette liste ignore Namespace des services : un service d'un autre groupe donne un tableau vide.")

f("description",
  "Problems to skip to read the next page. With 200 rows per page: 0, then 200, then 400.",
  "Problèmes à sauter pour lire la page suivante. Avec 200 lignes par page : 0, puis 200, puis 400.")

f("description",
  "Problems acknowledged in the daemon. If one is missing from the Findings table, look here.",
  "Problèmes acquittés dans le daemon. S'il en manque un dans le tableau Findings, regardez ici.")

f("description",
  "Power and carbon sources, and whether the daemon can read them. If none is configured, the carbon figures are estimates.\n\nA blank means the source is not used or has never been read.",
  "Sources de puissance et de carbone, et si le daemon arrive à les lire. Si aucune n'est configurée, les chiffres de carbone sont des estimations.\n\nUne case vide signifie que la source n'est pas utilisée ou n'a jamais été lue.")

# Column headers of the findings dashboard. Translated by replacing the whole
# JSON string rather than the `text` field alone: the same names key the
# organize and calculateField transformations, and translating only the header
# would break the column order and the computed column with no error anywhere.
# check_columns() below verifies that no reference dangles.
# --- 0.20.0: incidents frozen by alerting ---
f("description",
  "Incident to show in Incident findings. Click a row in Incidents to fill it in.",
  "Incident à afficher dans Findings de l'incident. Cliquez sur une ligne d'Incidents pour le remplir.")

f("description",
  "Incidents sent by your alerting, newest first. Click one to see the problems around it. The time range does not apply here.\n\nEnded stays blank while the alert is active. Capture says whether the daemon still had all the data from that moment.",
  "Incidents envoyés par votre système d'alerte, du plus récent au plus ancien. Cliquez sur l'un d'eux pour voir les problèmes qui l'entourent. La plage de temps ne s'applique pas ici.\n\nFin reste vide tant que l'alerte est active. Capture dit si le daemon avait encore toutes les données de ce moment.")

f("title", "Show this incident's findings", "Voir les findings de cet incident")

f("title", "Incident findings", "Findings de l'incident")


# --- new panels and labels, Prometheus dashboard ---
t("title", "Compatibility", "Compatibilité")

t("description",
  "Tells whether your daemon is recent enough for this dashboard.\n\nPartly compatible: the energy and carbon panels stay empty. Not compatible: the filters can hide findings. In both cases, upgrade the daemon.",
  "Indique si votre daemon est assez récent pour ce dashboard.\n\nPartiellement compatible : les panneaux d'énergie et de carbone restent vides. Non compatible : les filtres peuvent cacher des findings. Dans les deux cas, mettez le daemon à jour.")

t("legendFormat", "Dashboard compatibility", "Compatibilité du dashboard")

t("noValue", "Unknown", "Inconnu")

# --- display names of finding types and states, Prometheus dashboard ---
t("text", "Compatible", "Compatible")
t("text", "Partly compatible", "Partiellement compatible")
t("text", "Not compatible", "Non compatible")
t("text", "N+1 SQL", "N+1 SQL")
t("text", "N+1 HTTP", "N+1 HTTP")
t("text", "N+1 messaging", "N+1 messaging")
t("text", "Redundant SQL", "SQL redondant")
t("text", "Redundant HTTP", "HTTP redondant")
t("text", "Slow SQL", "SQL lent")
t("text", "Slow HTTP", "HTTP lent")
t("text", "Slow messaging", "Messaging lent")
t("text", "Excessive fanout", "Fanout excessif")
t("text", "Chatty service", "Service bavard")
t("text", "Pool saturation", "Saturation de pool")
t("text", "Serialized calls", "Appels sérialisés")

# --- new panels and labels, findings dashboard ---
f("title", "Compatibility", "Compatibilité")

f("description",
  "Tells whether your daemon is recent enough for this dashboard.\n\nBefore version 0.21.0, filters and pages are ignored and the tables show wrong data: upgrade the daemon.",
  "Indique si votre daemon est assez récent pour ce dashboard.\n\nAvant la version 0.21.0, les filtres et les pages sont ignorés et les tableaux affichent des données fausses : mettez le daemon à jour.")

f("noValue", "Unknown", "Inconnue")

f("title", "Correlations", "Corrélations")

f("description",
  "Problems that often appear together: after the source, the target follows within a few seconds. Empty until you turn on correlation in the daemon.\n\nTrigger rate: how often the target follows. Lift: how many times more often than by chance. q-value: the lower it is, the less likely a coincidence.",
  "Problèmes qui apparaissent souvent ensemble : après la source, la cible suit en quelques secondes. Vide tant que la corrélation n'est pas activée dans le daemon.\n\nTaux de déclenchement : la fréquence à laquelle la cible suit. Lift : combien de fois plus souvent que par hasard. q-value : plus elle est basse, moins une coïncidence est probable.")

# --- display names of finding types and states, findings dashboard ---
f("text", "Daemon $1 too old", "Daemon $1 trop ancien")
f("text", "Compatible, $1", "Compatible, $1")
f("text", "N+1 SQL", "N+1 SQL")
f("text", "N+1 HTTP", "N+1 HTTP")
f("text", "N+1 messaging", "N+1 messaging")
f("text", "Redundant SQL", "SQL redondant")
f("text", "Redundant HTTP", "HTTP redondant")
f("text", "Slow SQL", "SQL lent")
f("text", "Slow HTTP", "HTTP lent")
f("text", "Slow messaging", "Messaging lent")
f("text", "Excessive fanout", "Fanout excessif")
f("text", "Chatty service", "Service bavard")
f("text", "Pool saturation", "Saturation de pool")
f("text", "Serialized calls", "Appels sérialisés")


t("description",
  "CO₂e emitted per hour by your services' queries and calls, server manufacturing excluded. It also follows the electricity grid, so a drop is not always your doing.\n\n`avoidable` is the share caused by N+1 and redundant calls. It does not promise an equal saving.\n\nAll these figures are orders of magnitude: without power measurements, they can be off by about ten times either way.",
  "CO₂e émis par heure par les requêtes et les appels de vos services, hors fabrication des serveurs. Il suit aussi le réseau électrique : une baisse ne vient pas toujours de vous.\n\n`évitable` est la part due aux appels N+1 et redondants. Ce n'est pas une promesse d'économie équivalente.\n\nTous ces chiffres sont des ordres de grandeur : sans mesure de puissance, l'écart peut aller jusqu'à environ dix fois, dans un sens ou dans l'autre.")

f("description",
  "Problems recorded around the selected incident. Empty until you click one above.\n\nIf First seen is later than the start of the incident, the problem only appeared afterwards.",
  "Problèmes enregistrés autour de l'incident choisi. Vide tant que vous n'avez pas cliqué sur un incident au-dessus.\n\nSi Première détection est postérieure au début de l'incident, le problème n'est apparu qu'après.")

# --- 0.24.0: History (Hub) row, ack links, incident pages ---
f("label", "Incident skip rows", "Incidents à sauter")

f("description",
  "Incidents to skip to go further back: 0, then 50, then 100.",
  "Incidents à sauter pour remonter plus loin : 0, puis 50, puis 100.")

f("label", "perf-sentinel Hub", "Hub perf-sentinel")

f("description",
  "Optional. Datasource of your Perf Sentinel Hub, for the History (Hub) section. Its name must contain Hub.",
  "Facultatif. Source de données de votre Perf Sentinel Hub, pour la section Historique (Hub). Son nom doit contenir Hub.")

f("label", "Environment", "Environnement")

f("description",
  "Environment to show in the History (Hub) section. The list stays empty until Prometheus scrapes the Hub.",
  "Environnement à afficher dans la section Historique (Hub). La liste reste vide tant que Prometheus ne scrute pas le Hub.")

f("label", "Hub skip rows", "Lignes Hub à sauter")

f("description",
  "Problems to skip to read the next page of the Hub history.",
  "Problèmes à sauter pour lire la page suivante de l'historique du Hub.")

f("label", "Hub URL", "URL du Hub")

f("description",
  "Address of your Hub, without a final slash, for example https://hub.example.internal. The Ack links need it.",
  "Adresse de votre Hub, sans barre oblique finale, par exemple https://hub.example.internal. Les liens Acquitter en ont besoin.")

f("title", "Ack or revoke in the Hub", "Acquitter ou révoquer dans le Hub")
f("title", "History (Hub)", "Historique (Hub)")
f("title", "Findings history", "Historique des findings")

f("description",
  "Problems the Hub saw over the selected period, including those the daemon has since forgotten.\n\nIf Count gaps is not blank, some data is missing and the real count may be higher. The Ack links need Hub URL. Requires Hub 0.8.6.",
  "Problèmes vus par le Hub sur la période choisie, y compris ceux que le daemon a oubliés depuis.\n\nSi Manques du compte n'est pas vide, des données manquent et le compte réel peut être plus élevé. Les liens Acquitter ont besoin d'URL du Hub. Demande le Hub 0.8.6.")

# Statuses of the History (Hub) row.
f("text", "Active", "Actif")
f("text", "Likely resolved", "Probablement résolu")
f("text", "Not observed", "Non observé")

# --- 0.30.0: correlation episodes from the Hub ---
f("label", "Hub source", "Source Hub")

f("description",
  "Daemon to show in the Hub's correlation panels and incident markers.",
  "Daemon à afficher dans les panneaux de corrélation et les repères d'incident du Hub.")

f("name", "Hub incidents", "Incidents du Hub")
f("title", "Correlation episodes", "Épisodes de corrélation")

f("description",
  "Each line is a pair of problems, each bar a period when they kept appearing together.\n\nEmpty until correlation and the Hub export are on in the daemon. Requires Hub 0.6.0. Over a long period, the oldest bars can be missing.",
  "Chaque ligne est une paire de problèmes, chaque barre une période où ils n'ont cessé d'apparaître ensemble.\n\nVide tant que la corrélation et l'export vers le Hub ne sont pas activés dans le daemon. Demande le Hub 0.6.0. Sur une longue période, les barres les plus anciennes peuvent manquer.")

f("text", "Quiet", "Calme")
f("title", "Correlated pairs", "Paires corrélées")

f("description",
  "The same pairs as a table: how many periods, how strong the link was, and whether it is still active.\n\nClick a pair to open it in the Hub, once Hub URL is set.",
  "Les mêmes paires en tableau : le nombre de périodes, la force du lien, et s'il est toujours actif.\n\nCliquez sur une paire pour l'ouvrir dans le Hub, une fois URL du Hub renseignée.")

f("title", "Open this pair in the Hub", "Ouvrir cette paire dans le Hub")
f("text", "Closed", "Terminé")

f("title", "Detections today", "Détections du jour")
f("description",
  "How many times each problem was seen since midnight UTC. Filters and the time range do not apply here.\n\nExtra I/O ops counts the operations you could have avoided. The count starts again when the daemon restarts.",
  "Nombre de fois où chaque problème a été vu depuis minuit UTC. Les filtres et la plage de temps ne s'appliquent pas ici.\n\nOps I/O évitables compte les opérations que vous auriez pu éviter. Le compte repart de zéro quand le daemon redémarre.")

f("label", "Today (UTC day)", "Aujourd'hui (jour UTC)")
f("description",
  "Current day in UTC, filled in automatically.",
  "Jour courant en UTC, rempli automatiquement.")

# --- finding type legends, renamed by renameByRegex ---
t("renamePattern", "N+1 SQL$1", "N+1 SQL$1")
t("renamePattern", "N+1 HTTP$1", "N+1 HTTP$1")
t("renamePattern", "N+1 messaging$1", "N+1 messaging$1")
t("renamePattern", "Redundant SQL$1", "SQL redondant$1")
t("renamePattern", "Redundant HTTP$1", "HTTP redondant$1")
t("renamePattern", "Slow SQL$1", "SQL lent$1")
t("renamePattern", "Slow HTTP$1", "HTTP lent$1")
t("renamePattern", "Slow messaging$1", "Messaging lent$1")
t("renamePattern", "Excessive fanout$1", "Fanout excessif$1")
t("renamePattern", "Chatty service$1", "Service bavard$1")
t("renamePattern", "Pool saturation$1", "Saturation de pool$1")
t("renamePattern", "Serialized calls$1", "Appels sérialisés$1")


COLUMNS = [
    ("Severity", "Sévérité"),
    ("Operation", "Opération"),
    ("Acked via", "Acquitté via"),
    ("Last seen", "Vu le"),
    ("Est. impact (ops)", "Impact est. (ops)"),
    ("Active traces", "Traces actives"),
    ("Active traces cap", "Plafond traces actives"),
    ("Analysis queue", "File d'analyse"),
    ("Analysis queue cap", "Plafond file d'analyse"),
    ("Stored findings", "Findings stockés"),
    ("Stored findings cap", "Plafond findings stockés"),
    ("By", "Par"),
    ("Reason", "Motif"),
    ("Acknowledged", "Acquitté le"),
    ("Expires", "Expire le"),
    ("Configured", "Configuré"),
    ("Last scrape age (s)", "Âge du dernier relevé (s)"),
    ("Scrapes OK", "Relevés OK"),
    ("Scrapes failed", "Relevés en échec"),
    ("Started", "Début"),
    ("Ended", "Fin"),
    ("Kind", "Nature"),
    ("Window from", "Fenêtre du"),
    ("Window to", "Fenêtre au"),
    ("Ring reached", "Tampon remonte à"),
    ("Detail", "Détail"),
    ("First seen", "Première détection"),
    ("Grouping", "Namespace des services"),
    ("Compatibility", "Compatibilité"),
    ("Fix for", "Correctif pour"),
    ("Ack", "Acquitter"),
    ("Status", "Statut"),
    ("Acked on", "Acquitté le"),
    ("Acked by", "Acquitté par"),
    ("Source trace", "Trace source"),
    ("Target trace", "Trace cible"),
    ("Source service", "Service source"),
    ("Source type", "Type source"),
    ("Target service", "Service cible"),
    ("Target type", "Type cible"),
    ("Confidence", "Confiance"),
    ("Trigger rate", "Taux de déclenchement"),
    ("Lift", "Lift"),
    ("q-value", "q-value"),
    ("Co-occurrences", "Co-occurrences"),
    ("Source total", "Total source"),
    ("Median lag", "Délai médian"),
    ("Source operation", "Opération source"),
    ("Target operation", "Opération cible"),
    ("Pair", "Paire"),
    ("Episodes", "Épisodes"),
    ("Peak trigger rate", "Taux de déclenchement maximal"),
    ("Peak lift", "Lift maximal"),
    ("Min q-value", "q-value minimale"),
    ("Last episode", "Dernier épisode"),
    ("Retained", "Retenues"),
    ("Detections", "Détections"),
    ("Extra I/O ops", "Ops I/O évitables"),
    ("Count gaps", "Manques du compte"),
]

# Stays English on purpose: metric, label and API field names, snake_case
# legends, variable values, and the column headers spelled the same in both
# languages.
KEEP_EN = {
    "Prometheus", "Job", "Service", "perf-sentinel overview",
    "perf-sentinel findings", "perf-sentinel API", "Findings", "total", "Type", "Endpoint",
    "day", "Occurrences", "Ops/trace", "Trace", "Suggestion", "Signature", "Backend",
    "Version", "Uptime", "SQL p95", "HTTP p95", "Messaging p95",
    "Incident", "Incidents", "Namespace", "Capture", "Id", "Sources", "Code",
    # Variable options and states already left in English.
    "All", "true", "false", "DOWN", "UP", "OK", "REJECTING",
    "Daemon",
    # Field names a transformation, a data link or Grafana's annotation
    # mapping reads by name: translating one breaks it with no error.
    "time", "timeEnd", "title", "text", "pair", "state", "pair_key",
}


def translate_columns(text):
    """Renames the findings dashboard's columns everywhere they appear."""
    renamed = 0
    for en, fr in COLUMNS:
        en_key, fr_key = json.dumps(en, ensure_ascii=False), json.dumps(fr, ensure_ascii=False)
        if en_key in text and en != fr:
            text = text.replace(en_key, fr_key)
            renamed += 1
    return text, renamed


def check_columns(dashboard):
    """Every column a transformation names must exist on its panel, otherwise
    the column order or the computed column dies silently."""
    broken = []
    for panel in dashboard.get("panels", []):
        names = {c.get("text") for tgt in panel.get("targets", []) for c in tgt.get("columns", [])}
        for tr in panel.get("transformations", []):
            opts = tr.get("options", {})
            if tr.get("id") == "calculateField":
                binary = opts.get("binary", {})
                for side in ("left", "right"):
                    ref = binary.get(side)
                    if isinstance(ref, str) and ref and ref not in names:
                        broken.append("%s: calculateField %s -> %s" % (panel.get("title"), side, ref))
                names.add(opts.get("alias"))
            if tr.get("id") == "organize":
                for ref in list(opts.get("indexByName", {})) + list(opts.get("excludeByName", {})):
                    if ref not in names:
                        broken.append("%s: organize -> %s" % (panel.get("title"), ref))
    return broken


def check_coverage(dashboard, table):
    """Visible strings no entry covers: a panel added to the English file
    would stay English with nothing saying so."""
    covered = {v for _, en, fr in table for v in (en, fr)}
    covered |= {v for en, fr in COLUMNS for v in (en, fr)}
    # text covers value mapping texts and column headers.
    fields = ("title", "description", "label", "noValue", "legendFormat", "tooltip",
              "text", "displayName", "renamePattern")
    missing = []

    def walk(node):
        if isinstance(node, dict):
            for k, v in node.items():
                if k in fields and isinstance(v, str) and v.strip():
                    technical = ("{{" in v or v.endswith("/s") or v.startswith("$")
                                 or not re.search(r"[A-Za-z]", v))
                    if v not in covered and v not in KEEP_EN and not technical:
                        missing.append("%s: %s" % (k, v[:70]))
                else:
                    walk(v)
        elif isinstance(node, list):
            for v in node:
                walk(v)

    walk(dashboard)
    return missing


# --- link menu between the two dashboards ---
t("title", "perf-sentinel dashboards", "Dashboards perf-sentinel")
f("title", "perf-sentinel dashboards", "Dashboards perf-sentinel")

t("tooltip",
  "Opens the dashboard that names the operation and endpoint behind each finding.",
  "Ouvre le dashboard qui nomme l'opération et l'endpoint derrière chaque finding.")

f("tooltip",
  "Opens the overview: findings over time, energy, carbon and daemon health.",
  "Ouvre la vue d'ensemble : findings dans le temps, énergie, carbone et santé du daemon.")


def key(field, value):
    return '"%s": %s' % (field, json.dumps(value, ensure_ascii=False))


def translate(text, table):
    """Returns (text, translated, unknown). unknown lists strings found in
    neither language, which is what an upstream rewording looks like."""
    translated, unknown = 0, []
    for field, en, fr in table:
        en_key, fr_key = key(field, en), key(field, fr)
        if en_key in text:
            # A label spelled the same in both languages is not a translation.
            if en != fr:
                text = text.replace(en_key, fr_key)
                translated += 1
        elif fr_key not in text:
            unknown.append("%s: %s" % (field, en[:70]))
    return text, translated, unknown


def check_overrides(dashboard):
    """Every byName override must name a legendFormat that still exists on its
    own panel, otherwise the override is dead and nothing says so."""
    broken = []
    for panel in dashboard.get("panels", []):
        legends = {target.get("legendFormat") for target in panel.get("targets", [])}
        # An Infinity table names columns where a graph names legends, and a
        # computed column only exists after its transformation.
        legends |= {c.get("text") for tgt in panel.get("targets", []) for c in tgt.get("columns", [])}
        legends |= {tr.get("options", {}).get("alias") for tr in panel.get("transformations", [])}
        # A Prometheus table names its columns after the labels of its by (...).
        for tgt in panel.get("targets", []):
            if tgt.get("format") == "table":
                for group in re.findall(r"\bby\s*\(([^)]*)\)", tgt.get("expr", "")):
                    legends |= {label.strip() for label in group.split(",")}
        for override in panel.get("fieldConfig", {}).get("overrides", []):
            matcher = override.get("matcher", {})
            if matcher.get("id") == "byName" and matcher.get("options") not in legends:
                broken.append("%s -> %s" % (panel.get("title"), matcher.get("options")))
    return broken


def main():
    check_only = "--check" in sys.argv[1:]
    failed = False

    for name, table, columns in (
        ("grafana-dashboard.json", TABLE, False),
        ("grafana-findings-dashboard.json", FINDINGS, True),
    ):
        source = os.path.join(EXAMPLES, name)
        target = os.path.join(EXAMPLES, "FR", name.replace(".json", "-FR.json"))
        text = io.open(source, encoding="utf-8").read()

        text, translated, unknown = translate(text, table)
        if columns:
            text, renamed = translate_columns(text)
            translated += renamed
        dashboard = json.loads(text)

        problems = ["string found in neither language: %s" % u for u in unknown]
        problems += ["byName override matches no legend: %s" % b for b in check_overrides(dashboard)]
        problems += ["transformation names no column: %s" % b for b in check_columns(dashboard)]
        problems += ["not covered by the table, would stay in English: %s" % m
                     for m in check_coverage(dashboard, table)]

        current = io.open(target, encoding="utf-8").read() if os.path.exists(target) else None
        if check_only and current != text:
            problems.append("%s is not what the English file and this table produce, rerun without --check"
                            % os.path.relpath(target, ROOT))

        print("%s: %d strings translated" % (os.path.relpath(target, ROOT), translated))
        for line in problems:
            print("  %s" % line)
        failed = failed or bool(problems)

        if not check_only and not problems and current != text:
            io.open(target, "w", encoding="utf-8", newline="\n").write(text)
            print("  written")

    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
