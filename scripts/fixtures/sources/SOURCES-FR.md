# Sources scientifiques

Jeu d'essai, découpé dans le registre réel. Il garde la forme de chaque partie que la page lit.

## Lire une entrée

Chaque entrée porte un statut pris dans cette liste fermée. La liste ne s'étend que par un amendement de la spécification de conception.

| Statut | Couvre |
|---|---|
| revue à comité de lecture | un article accepté par une revue après relecture |
| conférence à comité de lecture | un article de conférence relu (ICSE, SIGMOD, ICDE, CCGrid, ISCA, ATC…) |
| atelier à comité de lecture | une relecture plus légère (PECS, HotPower, CLUSTER Workshops…) |
| prépublication non relue | arXiv, HAL, un rapport technique sans relecture |
| norme ou spécification | ISO/IEC 21031 (SCI), le GHG Protocol, la spécification SCI de la GSF |
| guide institutionnel | UNEP/SETAC, WBCSD, RGESN (Arcep, Arcom, ADEME) |
| jeu de données | Ember, SPECpower_ssj2008, Base Carbone de l'ADEME, Electricity Maps, flux des gestionnaires de réseau |
| mémoire ou thèse | un mémoire de master, une thèse de doctorat, un projet encadré |
| rapport d'industrie | une enquête ou un rapport d'entreprise, de fournisseur ou de constructeur, une page de méthodologie d'un fournisseur |
| documentation d'outil | la documentation, la page de méthodologie ou le blog d'un outil ou d'un modèle |

Chaque ligne « Lecture » commence par un niveau de lecture pris dans cette liste fermée, jamais plus fort que ce qui a été lu, puis dit ce qui a été lu, où, et quand la vérification a eu lieu, sous la forme `vérifié en <AAAA-MM>`.

| Niveau de lecture | Couvre |
|---|---|
| texte intégral | le texte entier de la version ou de la page nommée après le niveau, avec la mention de toute partie laissée de côté |
| quelques sections | les sections, chapitres, pages ou figures nommés après le niveau, pas le texte entier |
| résumé seulement | le résumé seul, tiré de la notice ou de l'index nommé après le niveau |
| `via <source>` | la source lue au travers de ce qui est nommé (script, client ou autre publication), pas en elle-même |
| page consultée | un portail, une plateforme ou une page atteints et vérifiés, sans que leur contenu soit redérivé, sous la forme `page consultée en <AAAA-MM>` |

Une entrée suit ce gabarit. Le titre est la clé auteur-année, identique dans le registre anglais et le registre français, pour que les ancres soient les mêmes dans les deux langues.

    ### Khan et al. 2018

    - **Référence :** <auteurs>, "<titre>", <venue> <volume(numéro)>, <année>. doi:<DOI> (prépublication arXiv:<id> si pertinent).
    - **Statut :** <statut de la liste ci-dessus>
    - **Lecture :** <niveau de lecture de la liste ci-dessus>, <ce qui a été lu et où>, vérifié en <AAAA-MM>.
    - **Établit :** <une ou deux phrases fidèles à la source>
    - **Utilisée dans Perf Sentinel pour :** <lien vers la section de doc ou la constante>
    - **Ne soutient pas :** <seulement quand un usage abusif est tentant>

## Ajouter une source

1. Ajoutez l'entrée sous son domaine, avec le gabarit ci-dessus et un statut pris dans la liste.
2. Commencez la ligne « Lecture » par un niveau de lecture de la liste, puis dites ce qui a réellement été lu et quand. Un jeu de données lu par un script de rafraîchissement ou une API s'écrit « via <script ou API>, vérifié en <AAAA-MM> ».
3. N'écrivez dans la ligne « Établit » rien que le lecteur n'ait vu dans la source.
4. Ajoutez la même entrée, avec le même titre et les mêmes identifiants, au [registre anglais](../SOURCES.md).
5. Donnez à un nouveau chiffre du moteur sa ligne dans les deux tableaux.

`scripts/check-sources.sh` échoue quand :

- un DOI ou un identifiant arXiv cité dans `docs/` ou `crates/` manque au registre anglais
- un identifiant du registre anglais manque à ce registre

`scripts/check_sources_registry.py` échoue quand :

- une entrée omet un champ, ou porte un statut ou un niveau de lecture hors des listes fermées
- une entrée diffère de son pendant anglais par le statut, le niveau de lecture, le domaine ou la ligne « Ne soutient pas »
- une ligne du tableau [Chiffres](#chiffres) cite une ancre qui n'est celle d'aucune entrée, ou diffère de sa ligne anglaise
- une ligne marquée `vérifié` diffère de sa constante dans les sources Rust
- un domaine qui a des entrées n'a pas de ligne « Utilisé pour »
- un point de [Ce que Perf Sentinel ne prétend pas savoir](#ce-que-perf-sentinel-ne-prétend-pas-savoir) ne renvoie à aucune entrée
- un titre de domaine français n'a pas l'ancre anglaise

## Ce que Perf Sentinel ne prétend pas savoir

Aucune entrée de ce registre ne fonde les points ci-dessous, comme le dit l'entrée liée ou la ligne du tableau [Chiffres](#chiffres).

### Un coût énergétique mesuré par opération d'E/S

Aucune étude ne valide un coefficient d'énergie par opération : `ENERGY_PER_IO_OP_KWH` est un ordre de grandeur borné à ×/÷10 par `K_E_IO_PROXY`, ou à ×/÷2 par `K_E_IO_PROXY_CALIBRATED` une fois calibré, et [Perdigão Batista et al. 2026](#perdigão-batista-et-al-2026) ne soutient ni un tel coefficient ni son erreur.

### Un coût par verbe SQL

Les poids par verbe SQL sont une heuristique, pas des mesures de banc d'essai, et aucune source ne mesure un coût par verbe SQL : [Tsirogiannis et al. 2010](#tsirogiannis-et-al-2010) n'en mesure aucun.

### Le carbone embarqué par requête

L'allocation du carbone embarqué par requête n'a pas de source, et [Boavizta](#boavizta) ne la soutient pas.

### Ce que fait gagner une correction

[UNEP/SETAC 2011](#unepsetac-2011) définit l'approche attributionnelle et ne soutient pas un chiffre de ce que fait gagner une correction.

<a id="energy-measurement-and-power-models"></a>

## Mesure de l'énergie et modèles de puissance

*Utilisé pour :* le terme d'énergie E, ses bornes et le terme de transport réseau.

### Hackenberg et al. 2015

- **Référence :** D. Hackenberg, R. Schöne, T. Ilsche, D. Molka, J. Schuchart, R. Geyer, "An Energy Efficiency Feature Survey of the Intel Haswell Processor", IEEE IPDPS Workshops (IPDPSW) 2015, p. 896-904. doi:10.1109/IPDPSW.2015.70
- **Statut :** atelier à comité de lecture
- **Lecture :** texte intégral, copie des auteurs, vérifié en 2026-12.
- **Établit :** Sur un serveur Haswell (2x Xeon E5-2680 v3) face à un analyseur étalonné de puissance en courant alternatif, la puissance RAPL du package et de la DRAM suit presque parfaitement la puissance alternative (ajustement quadratique, R > 0,9998, résidus sous 3 W). Le reste comprend les ventilateurs, les pertes de l'alimentation et les régulateurs de la carte, d'où « the absolute calibration of RAPL cannot be confirmed ».
- **Utilisée dans Perf Sentinel pour :** `K_E_RAPL` dans `score/uncertainty.rs`, [ENERGY-FR.md, sources](ENERGY-FR.md#sources), [METHODOLOGY-FR.md, ancrage dans la littérature](METHODOLOGY-FR.md#ancrage-dans-la-littérature), [SCHEMA-FR.md, bornes de carbone](SCHEMA-FR.md#bornes-de-carbone-v19).
- **Ne soutient pas :** un étalonnage absolu de RAPL, les processeurs AMD, une précision par service ou par requête.

### Schöne et al. 2021

- **Référence :** R. Schöne, T. Ilsche, M. Bielert, M. Velten, M. Schmidl, D. Hackenberg, "Energy Efficiency Aspects of the AMD Zen 2 Architecture", IEEE Cluster 2021, p. 562-571. doi:10.1109/Cluster48925.2021.00087 (prépublication arXiv:2108.00808v2).
- **Statut :** conférence à comité de lecture
- **Lecture :** texte intégral de la v2 arXiv, vérifié en 2026-12. La version IEEE n'a pas été lue (connexion requise).
- **Établit :** Sur un serveur Zen 2 EPYC 7502 face à un analyseur de puissance externe, les valeurs RAPL d'AMD sont modélisées et non mesurées, il n'y a pas de domaine DRAM, l'énergie des accès mémoire n'est pas entièrement captée, et les lectures « should be considered inaccurate ».
- **Utilisée dans Perf Sentinel pour :** la réserve AMD sur `K_E_RAPL` dans `score/uncertainty.rs`, [ENERGY-FR.md, sources](ENERGY-FR.md#sources), [METHODOLOGY-FR.md, ancrage dans la littérature](METHODOLOGY-FR.md#ancrage-dans-la-littérature).
- **Ne soutient pas :** un pourcentage d'erreur (l'article n'en publie aucun), Zen 3 ou Zen 4.

### Raffin et al. 2025

- **Référence :** G. Raffin, D. Trystram, O. Richard, "Alumet: A Modular Framework to Standardize the Measurement of Energy Consumption", atelier PECS 2025, dans Euro-Par 2025: Parallel Processing Workshops, Lecture Notes in Computer Science, p. 161-172, paru en 2026. doi:10.1007/978-3-032-19144-1_13
- **Statut :** atelier à comité de lecture
- **Lecture :** résumé seulement, par les programmes de PECS 2025 et d'Euro-Par 2025 et la notice Crossref, vérifié en 2026-12.
- **Parties lues :** le résumé.
- **Non lu :** le corps de l'article.
- **Établit :** Alumet est un framework modulaire conçu comme un standard extensible de mesure de l'énergie sur des piles matérielles et logicielles variées.
- **Utilisée dans Perf Sentinel pour :** nommer le framework derrière le backend recommandé, [ENERGY-FR.md, l'échelle de fidélité](ENERGY-FR.md#léchelle-de-fidélité).
- **Ne soutient pas :** une affirmation de précision sur Alumet.

### Guan et al. 2023

- **Référence :** X. Guan, N. Bashir, D. Irwin, P. Shenoy, "WattScope: Non-intrusive Application-level Power Disaggregation in Datacenters", IFIP Performance 2023, publié dans Performance Evaluation 162, art. 102369, 2023. doi:10.1016/j.peva.2023.102369 (prépublication arXiv:2309.12612).
- **Statut :** revue à comité de lecture
- **Lecture :** quelques sections, v1 arXiv, vérifié en 2026-12.
- **Parties lues :** section 2 et figure 1.
- **Non lu :** le reste de l'article.
- **Établit :** Sur un serveur classique d'un maximum de 175 W, mesuré par un wattmètre externe, RAPL ne capte que 30 à 40 % de la puissance totale du serveur, avec des erreurs de 75 à 110 W selon l'utilisation.
- **Utilisée dans Perf Sentinel pour :** [LIMITATIONS-FR.md, ce que couvre une attribution purement logicielle](LIMITATIONS-FR.md#ce-que-couvre-une-attribution-purement-logicielle), [ENERGY-FR.md, l'échelle de fidélité](ENERGY-FR.md#léchelle-de-fidélité).
- **Ne soutient pas :** une part générale de la puissance à la prise captée par RAPL.

### Moawad et al. 2026

- **Référence :** Y. Moawad, K. West, V. Bountris, P. Thamm, Y. Elkhatib, L. Thamsen, "How Accurately Can the Energy Use of Spark Applications Be Estimated Based on Resource Utilisation?", 2026. arXiv:2608.09359
- **Statut :** prépublication non relue
- **Lecture :** texte intégral de la v1 arXiv, vérifié en 2026-12.
- **Établit :** Face à l'énergie RAPL du package et de la DRAM pour Spark sur Kubernetes, des modèles linéaires d'utilisation sous-estiment l'énergie du package de 16 à 30 %, avec des écarts-types de 10 à 16 points. Le coefficient mémoire de Cloud Carbon Footprint se trompe d'environ -1,5 % sur du bare metal AWS et de +55 % sur un cluster sur site.
- **Utilisée dans Perf Sentinel pour :** `K_E_IO_PROXY`, `K_E_CLOUD_SPECPOWER` et `HOST_MODELED` dans `score/uncertainty.rs`, [SCHEMA-FR.md, bornes de carbone](SCHEMA-FR.md#bornes-de-carbone-v19), [METHODOLOGY-FR.md, bornes de carbone](METHODOLOGY-FR.md#bornes-de-carbone).
- **Ne soutient pas :** une erreur par rapport à la puissance à la prise (la référence est RAPL), un coefficient par opération I/O.

### Perdigão Batista et al. 2026

- **Référence :** C. Perdigão Batista, D. Conan, S. Chabridon, "Spanergy: Energy-Aware Distributed Tracing for Microservices", IEEE CCGrid 2026, p. 276-286. doi:10.1109/CCGrid68966.2026.00036 (prépublication arXiv:2607.24902).
- **Statut :** conférence à comité de lecture
- **Lecture :** quelques sections, résumé, méthode, validation et résultats de la v1 arXiv, vérifié en 2026-12. La version CCGrid n'a pas été lue.
- **Parties lues :** résumé, méthode, validation et résultats de la v1 arXiv.
- **Non lu :** les autres sections et la version CCGrid.
- **Établit :** Spanergy attribue aux spans d'une trace la puissance mesurée de chaque microservice. Sa validation vérifie la conservation de l'énergie, pas un compteur indépendant par requête, et les signaux de sa matrice de corrélation corrèlent avec le wattmètre à r = 0,32 à 0,61 (section V-F). L'activation du tracing OpenTelemetry a augmenté l'énergie de l'expérience de 59,1 %.
- **Utilisée dans Perf Sentinel pour :** `K_E_IO_PROXY` dans `score/uncertainty.rs`, [SCHEMA-FR.md, bornes de carbone](SCHEMA-FR.md#bornes-de-carbone-v19), [METHODOLOGY-FR.md, bornes de carbone](METHODOLOGY-FR.md#bornes-de-carbone).
- **Ne soutient pas :** un coefficient d'énergie par opération ni son erreur.

### Mytton et al. 2024

- **Référence :** D. Mytton, D. Lundén, J. Malmodin, "Network energy use not directly proportional to data volume: The power model approach for more reliable network energy consumption calculations", Journal of Industrial Ecology 28(4), p. 966-980, 2024. doi:10.1111/jiec.13512
- **Statut :** revue à comité de lecture
- **Lecture :** résumé seulement, vérifié en 2026-12. Le texte intégral n'a pas pu être récupéré (HTTP 403 chez l'éditeur).
- **Parties lues :** le résumé.
- **Non lu :** le texte intégral.
- **Établit :** L'énergie du réseau n'est pas directement proportionnelle au volume de données, si bien que de simples calculs d'intensité énergétique en kWh par gigaoctet « are insufficient », et les auteurs proposent à la place une approche par modèle de puissance.
- **Utilisée dans Perf Sentinel pour :** le statut directionnel du terme de transport, [LIMITATIONS-FR.md, énergie de transport réseau](LIMITATIONS-FR.md#énergie-de-transport-réseau), [design 05, énergie de transport réseau](design/05-GREENOPS-AND-CARBON-FR.md#énergie-de-transport-réseau).
- **Ne soutient pas :** une valeur en kWh/Go pour le terme de transport.

<a id="grid-carbon-intensity-pue-and-grid-data"></a>

## Intensité carbone du réseau, PUE et données du réseau électrique

*Utilisé pour :* l'intensité du réseau I, le PUE et leurs bornes.

### Ember 2025

- **Référence :** Ember, données électriques annuelles, format long, CC BY 4.0. https://ember-energy.org/data/
- **Statut :** jeu de données
- **Lecture :** via `scripts/refresh-carbon-data.py`, vérifié en 2026-12.
- **Parties lues :** la colonne `emissions_intensity_gco2_kwh_total_generation_per_country_and_year`.
- **Non lu :** les autres colonnes.
- **Établit :** L'intensité CO2 de l'électricité produite, par pays, dernière année disponible pour chaque pays.
- **Utilisée dans Perf Sentinel pour :** les lignes nationales de la table annuelle (`score/carbon_data.rs`, `CARBON_TABLE_VINTAGE` = `ember-2025`) et les niveaux des profils horaires, [METHODOLOGY-FR.md, CO2 opérationnel](METHODOLOGY-FR.md#co2-opérationnel), [design 05, données d'intensité carbone](design/05-GREENOPS-AND-CARBON-FR.md#données-dintensité-carbone).
- **Ne soutient pas :** les réseaux infranationaux, une intensité fondée sur la consommation.

### Uptime Institute 2025

- **Référence :** D. Donnellan, A. Lawrence, D. Bizo, O. Rogers, P. Judge, J. Davis, M. Smolaks, R. Weinschenk, *Uptime Institute Global Data Center Survey 2025*, UII Keynote Report 180, juillet 2025.
- **Statut :** rapport d'industrie
- **Lecture :** quelques sections, section PUE (p. 7 et 8, figure 2), vérifié en 2026-12.
- **Parties lues :** la section PUE.
- **Non lu :** le reste du rapport.
- **Établit :** Le PUE annuel des répondants avait une moyenne pondérée de 1,54 en 2025 (n = 681), après 1,58 en 2023 et 1,56 en 2024, la sixième année où ce chiffre a à peine bougé.
- **Utilisée dans Perf Sentinel pour :** `GENERIC_PUE` = 1,5 dans `score/carbon.rs`, [design 05, valeurs PUE](design/05-GREENOPS-AND-CARBON-FR.md#valeurs-pue).

### AWS 2024

- **Référence :** Amazon, page de durabilité "AWS Cloud". https://sustainability.aboutamazon.com/products-services/aws-cloud
- **Statut :** rapport d'industrie
- **Lecture :** page consultée en 2026-12.
- **Parties lues :** la page.
- **Non lu :** les pages qu’elle relie.
- **Établit :** Un PUE moyen mondial de 1,15 pour 2024 et de 1,14 pour 2025.
- **Utilisée dans Perf Sentinel pour :** le PUE AWS de 1,15 dans `Provider::pue` (`score/carbon.rs`), [design 05, valeurs PUE](design/05-GREENOPS-AND-CARBON-FR.md#valeurs-pue).

<a id="life-cycle-embodied-carbon-and-accounting-frameworks"></a>

## Cycle de vie, carbone embarqué et cadres comptables

*Utilisé pour :* le terme embarqué M, le cadre SCI de la formule carbone, le modèle d'incertitude et la part évitable.

### Boavizta

- **Référence :** Boavizta, documentation de BoaviztAPI (pages "Error margin" et "Consumption profiles") et ticket Boavizta/boaviztapi#214. https://doc.api.boavizta.org/, https://github.com/Boavizta/boaviztapi/issues/214
- **Statut :** documentation d'outil
- **Lecture :** texte intégral des deux pages de documentation et du ticket #214, vérifié en 2026-12.
- **Établit :** Le `min` et le `max` de BoaviztAPI ne couvrent que l'incertitude de configuration, évaluée par des scénarios extrêmes : « We do not take into account the error margin from the impact factors in the API », et les marges d'erreur des profils de consommation ne sont « not yet implemented ». Une réponse de GWP embarqué citée dans le ticket #214 s'étend de x0,40 à x3,16 autour de sa valeur centrale.
- **Utilisée dans Perf Sentinel pour :** `K_EMBODIED` dans `score/uncertainty.rs`, [SCHEMA-FR.md, bornes de carbone](SCHEMA-FR.md#bornes-de-carbone-v19), [METHODOLOGY-FR.md, bornes de carbone](METHODOLOGY-FR.md#bornes-de-carbone), le terme embarqué, [design 05, carbone embarqué](design/05-GREENOPS-AND-CARBON-FR.md#carbone-embarqué-terme-m).
- **Ne soutient pas :** l'allocation du carbone embarqué par requête (aucune source n'existe, comme le dit le code), un intervalle de confiance statistique.

### UNEP/SETAC 2011

- **Référence :** UNEP/SETAC Life Cycle Initiative, *Global Guidance Principles for Life Cycle Assessment Databases: A Basis for Greener Processes and Products* (« Shonan Guidance Principles »), dir. G. Sonnemann et B. Vigon, UNEP, Paris, 2011.
- **Statut :** guide institutionnel
- **Lecture :** texte intégral, définitions vérifiées mot pour mot, vérifié en 2026-12.
- **Établit :** Les définitions du glossaire de l'approche attributionnelle (p. 132) et de l'approche conséquentielle (p. 133).
- **Utilisée dans Perf Sentinel pour :** [METHODOLOGY-FR.md, l'énergie évitable est une part attributionnelle](METHODOLOGY-FR.md#lénergie-évitable-est-une-part-attributionnelle), [ENERGY-FR.md, ce que les chiffres ne sont pas](ENERGY-FR.md#ce-que-les-chiffres-ne-sont-pas), [LIMITATIONS-FR.md](LIMITATIONS-FR.md#lévitable-est-une-part-attributionnelle-pas-une-économie).
- **Ne soutient pas :** un chiffre de ce que fait gagner une correction.

### GHG Protocol 2011

- **Référence :** GHG Protocol, *Quantitative Inventory Uncertainty*, guide associé au Product Standard et au Corporate Value Chain (Scope 3) Standard, PDF non daté (fichier créé en octobre 2011). https://ghgprotocol.org/sites/default/files/Quantitative%20Uncertainty%20Guidance.pdf
- **Statut :** norme ou spécification
- **Lecture :** texte intégral, sauf l'équation de propagation qui est une image, vérifié en 2026-12.
- **Établit :** Pour les données d'activité et les facteurs d'émission, la loi log-normale « is often determined to be a reasonable fit ». L'intervalle géométrique à 95 % approché va de moyenne / GSD² à moyenne x GSD². Les facteurs de la matrice de pedigree se combinent en sommant les carrés des logarithmes et « are ultimately based on expert judgment ».
- **Utilisée dans Perf Sentinel pour :** le modèle `ghg_lognormal_bounds_v1` de `score/uncertainty.rs`, [METHODOLOGY-FR.md, bornes de carbone](METHODOLOGY-FR.md#bornes-de-carbone), [LIMITATIONS-FR.md, incertitude](LIMITATIONS-FR.md#incertitude--bornes-dérivées-terme-à-terme), [REPORTING-FR.md](REPORTING-FR.md).
- **Ne soutient pas :** une valeur de facteur, la somme des bornes entre termes (règle prudente propre à Perf Sentinel).

<a id="database-and-software-energy"></a>

## Énergie des bases de données et du logiciel

*Utilisé pour :* la prémisse et les réserves des coefficients par opération, et le classement par chiffres relatifs.

### Tsirogiannis et al. 2010

- **Référence :** D. Tsirogiannis, S. Harizopoulos, M. A. Shah, "Analyzing the energy efficiency of a database server", ACM SIGMOD 2010, p. 231-242. doi:10.1145/1807167.1807194
- **Statut :** conférence à comité de lecture
- **Lecture :** résumé seulement, par un index de résumés, vérifié en 2026-12. Le texte intégral n'a pas pu être lu (HTTP 403 chez ACM, copie tierce vide).
- **Parties lues :** le résumé.
- **Non lu :** le corps de l'article.
- **Établit :** Les opérations courantes d'une base de données peuvent parcourir toute la plage de puissance dynamique d'un serveur, et la puissance CPU de différents opérateurs à utilisation CPU égale « can differ by as much as 60% ».
- **Utilisée dans Perf Sentinel pour :** l'idée que les familles d'opérations n'ont pas le même coût et la réserve sur les ratios par comptage, [ENERGY-FR.md, ce que les chiffres ne sont pas](ENERGY-FR.md#ce-que-les-chiffres-ne-sont-pas), [LIMITATIONS-FR.md, coefficients énergétiques par opération](LIMITATIONS-FR.md#coefficients-énergétiques-par-opération), [design 05, coefficients énergétiques par opération](design/05-GREENOPS-AND-CARBON-FR.md#coefficients-énergétiques-par-opération).
- **Ne soutient pas :** les poids par verbe SQL (l'article ne mesure aucun verbe SQL), un chiffre d'énergie par requête.

### Ruch 2025

- **Référence :** J. Ruch, *Towards Greener Software: Measuring Performance and Energy Efficiency of Enterprise Applications*, projet de master MSE, OST Eastern Switzerland University of Applied Sciences, 2025, encadré par O. Zimmermann.
- **Statut :** mémoire ou thèse
- **Lecture :** résumé seulement, par la fiche de projet de l'OST, vérifié en 2026-12.
- **Parties lues :** le résumé de la thèse.
- **Non lu :** la thèse elle-même.
- **Établit :** La performance et la consommation des deux applications Java et Spring Boot mesurées dépendent fortement du matériel, du système d'exploitation et des détails d'implémentation, tandis que « the relative distribution of energy consumption is comparable across different test environments and enterprise applications ».
- **Utilisée dans Perf Sentinel pour :** classer par chiffres relatifs plutôt que par puissance absolue, [METHODOLOGY-FR.md, ancrage dans la littérature](METHODOLOGY-FR.md#ancrage-dans-la-littérature).
- **Ne soutient pas :** une généralisation au-delà des applications mesurées.

<a id="statistics-correlation-rates-and-proportions"></a>

## Statistiques : corrélation, taux et proportions

*Utilisé pour :* les statistiques du Hub.

Aucune entrée pour l'instant.

<a id="facteurs-de-jugement"></a>

## Chiffres

Chaque chiffre du moteur, avec sa valeur et les entrées sur lesquelles il repose. Une ligne `jugement` est un choix propre à Perf Sentinel : une source peut éclairer un jugement, elle n'en fixe pas la valeur. Une ligne `sourcé` tient sa valeur des entrées sur lesquelles elle repose.

- **Valeur affichée** est la valeur telle que l'écrit la documentation. **Valeur machine** est la valeur exacte dans l'unité du code, identique dans les deux registres : une valeur par constante, dans l'ordre de **Identifiant**. Un facteur s'écrit `(bas, haut)`, et `—` marque une ligne sans valeur unique.
- **Terme** situe le chiffre dans l'estimation (`E`, `I`, `PUE`, `M`, `réseau`) ou en dehors (`détection`, `modèle`).
- **Repose sur** liste les entrées qui fondent le chiffre. **Ne soutiennent pas** liste les entrées dont la ligne « Ne soutient pas » s'applique à lui. Un chiffre peut ne reposer sur aucune entrée et avoir pourtant des entrées qui ne le soutiennent pas.
- **CI** vaut `vérifié` quand `scripts/check_sources_registry.py` lit chaque constante dans son fichier Rust et la compare à **Valeur machine**. Elle vaut `non vérifié par la CI` pour une forme que le script ne sait pas lire : un bras de `match`, une valeur par défaut de structure, une chaîne, une ligne de table, un fichier du Hub ou la formule.

| Valeur affichée | Valeur machine | Identifiant | Fichier | Terme | Nature | Pourquoi | Repose sur | Ne soutiennent pas | CI |
|---|---|---|---|---|---|---|---|---|---|
| ×/÷10 | 10 | `K_E_IO_PROXY` | `score/uncertainty.rs` | E | jugement | Aucune étude ne valide un coefficient d'énergie par opération. Éclairé par [Moawad et al. 2026](#moawad-et-al-2026) et [Perdigão Batista et al. 2026](#perdigão-batista-et-al-2026). | [Moawad et al. 2026](#moawad-et-al-2026), [Perdigão Batista et al. 2026](#perdigão-batista-et-al-2026) | [Perdigão Batista et al. 2026](#perdigão-batista-et-al-2026) | vérifié |
| ×/÷2 | 2 | `K_E_IO_PROXY_CALIBRATED` | `score/uncertainty.rs` | E | jugement | La mesure d'étalonnage plus son extrapolation au trafic courant, sans source. | — | — | vérifié |
| ×/÷1,5 | 1.5 | `K_E_RAPL` | `score/uncertainty.rs` | E | jugement | Aucune étude ne donne ce facteur. Éclairé par [Hackenberg et al. 2015](#hackenberg-et-al-2015), Jay et al. 2023, McCullough et al. 2011, réserve AMD tirée de [Schöne et al. 2021](#schöne-et-al-2021). | [Hackenberg et al. 2015](#hackenberg-et-al-2015), [Schöne et al. 2021](#schöne-et-al-2021) | [Hackenberg et al. 2015](#hackenberg-et-al-2015), [Schöne et al. 2021](#schöne-et-al-2021), [Raffin et al. 2025](#raffin-et-al-2025), [Guan et al. 2023](#guan-et-al-2023) | vérifié |
| ×/÷2 | 2; (2, 2) | `K_E_CLOUD_SPECPOWER`, `HOST_MODELED` | `score/uncertainty.rs` | E | jugement | Aucun chiffre de précision n'existe pour le cloud SPECpower. Éclairé par [Moawad et al. 2026](#moawad-et-al-2026) et McCullough et al. 2011. | [Moawad et al. 2026](#moawad-et-al-2026) | — | vérifié |
| 1,5 | 1.5 | `GENERIC_PUE` | `score/carbon.rs` | PUE | sourcé | La moyenne pondérée du PUE dans l'enquête de l'Uptime Institute, 1,54 en 2025, arrondie à une décimale. | [Uptime Institute 2025](#uptime-institute-2025) | — | vérifié |
| AWS 1,15 ; GCP 1,09 ; Azure 1,17 ; OVHcloud 1,24 ; Scaleway 1,375 ; `Outscale` et `Generic` prennent `GENERIC_PUE` | 1.15; 1.09; 1.17; 1.24; 1.375 | `Provider::pue` | `score/carbon.rs` | PUE | sourcé | Le PUE moyen que chaque fournisseur publie pour son propre parc : AWS pour 2024, Google sur douze mois, Microsoft et OVHcloud pour l'exercice 2025, Scaleway pour 2024. | [AWS 2024](#aws-2024) | — | non vérifié par la CI |
| `ember-2025` | ember-2025 | `CARBON_TABLE_VINTAGE` | `score/carbon_data.rs` | I | sourcé | Les lignes nationales de la table annuelle portent l'intensité d'Ember fondée sur la production, dernière année par pays. | [Ember 2025](#ember-2025) | [Ember 2025](#ember-2025) | non vérifié par la CI |
| ×/÷3 | 3 | `K_EMBODIED` | `score/uncertainty.rs` | M | jugement | Éclairé par l'enveloppe de configuration de [Boavizta](#boavizta). Aucune source n'existe pour l'allocation par requête. | [Boavizta](#boavizta) | [Boavizta](#boavizta) | vérifié |
| bas ÷1, haut ×2 | (1, 2) | `HOST_MEASURED` | `score/uncertainty.rs` | E | jugement | Sans source. | — | [Raffin et al. 2025](#raffin-et-al-2025), [Guan et al. 2023](#guan-et-al-2023) | vérifié |
| 1e-7 kWh par opération | 1e-7 kWh | `ENERGY_PER_IO_OP_KWH` | `score/carbon.rs` | E | jugement | Un ordre de grandeur, pas une valeur mesurée. Sa borne est `K_E_IO_PROXY`. | — | [Moawad et al. 2026](#moawad-et-al-2026), [Perdigão Batista et al. 2026](#perdigão-batista-et-al-2026) | vérifié |
| SELECT 0,5 ; INSERT 1,5 ; UPDATE 1,5 ; DELETE 1,2 ; autres 1,0 | 0.5; 1.5; 1.5; 1.2; 1.0 | `SQL_SELECT_COEFF`, `SQL_INSERT_COEFF`, `SQL_UPDATE_COEFF`, `SQL_DELETE_COEFF`, `SQL_OTHER_COEFF` | `score/carbon.rs` | E | jugement | Une heuristique, pas des mesures de banc d'essai. Aucune source ne mesure un coût par verbe SQL. | — | [Tsirogiannis et al. 2010](#tsirogiannis-et-al-2010) | vérifié |
| 24 valeurs horaires chacune, en gCO2/kWh : `ca-central-1` 12 à 14 ; `ap-northeast-1` 430 à 485 ; `ap-southeast-1` 472,7 à 511,7 ; `ap-south-1` 629,8 à 702,7 ; `sa-east-1` 83,6 à 105,3 | — | `FLAT_YEAR_PROFILES` | `score/carbon_profiles.rs` | I | jugement | Formes horaires estimées à la main, sans publication ni dérivation traçable. Les niveaux de `ca-central-1` et `sa-east-1` viennent de `MANUAL_CARBON_ROWS` dans `score/carbon.rs`. | — | — | non vérifié par la CI |
| ratios 3 et 1,5 ; saturation 0,9 ; 2 incidents antérieurs ; part 0,5 ; facteur 2 | — | `HighIntensityRatio`, `MediumIntensityRatio`, `SaturationBoost`, `RecurrenceMinEarlier`, `RecurrenceHighShare`, `RecurrenceHighFactor` | Hub, [`Links/IncidentLinkRules.cs`](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/PerfSentinelHub/Links/IncidentLinkRules.cs) | détection | jugement | Règles de liaison des incidents du Hub, sans source. | — | — | non vérifié par la CI |
| intervalle à 95 %, de la valeur ÷ k à la valeur × k, k = GSD² | ghg_lognormal_bounds_v1 | `UNCERTAINTY_MODEL` | `score/uncertainty.rs` | modèle | sourcé | La convention log-normale du guide d'incertitude du GHG Protocol, dont l'intervalle géométrique approché à 95 % va de la moyenne ÷ GSD² à la moyenne × GSD². | [GHG Protocol 2011](#ghg-protocol-2011) | [GHG Protocol 2011](#ghg-protocol-2011) | non vérifié par la CI |

## Corrections

Erreurs dans les citations ou les chiffres de Perf Sentinel, trouvées puis corrigées.

| Date ou version | Ce qui était publié | Ce qui est corrigé | Commit ou version |
|---|---|---|---|
| 0.8.7 (2026-06-10) | Une citation sur l'énergie des bases de données renvoyant à un article VLDB 2010 qui n'existe pas | Remplacée par l'article réel, Xu et al. 2010, ICDE 2010 | `5aeb5124` |
| v0.50.1 (2026-11-26) | Des poids par verbe SQL présentés comme tirés de bancs d'essai de serveurs de bases de données | « A heuristic, not benchmark measurements », et Tsirogiannis et al. 2010 n'est plus présenté comme fondant les poids par verbe | `0e6d0a15` |
| 0.51.0 (2026-12-06) | Une fourchette fixe de x2 autour de chaque chiffre carbone | Des bornes dérivées terme à terme | `5054561b` |
