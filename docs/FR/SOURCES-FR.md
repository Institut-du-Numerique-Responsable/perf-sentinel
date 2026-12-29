# Sources scientifiques

Ce registre recense chaque source derrière un chiffre, un facteur ou une affirmation de Perf Sentinel, avec son statut, la façon dont elle a été lue, ce qu'elle établit et l'usage qu'en fait Perf Sentinel.
Le statut dit quelle relecture la source a reçue, pas si elle a raison. La ligne « Lecture » dit quelle part du texte a été vue, et la ligne « Parties lues » lesquelles : une entrée lue par son résumé n'affirme que ce que dit le résumé.
Chaque entrée a été vérifiée en décembre 2026, sauf mention contraire dans sa ligne « Lecture ».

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

Chaque ligne « Lecture » commence par un niveau de lecture pris dans cette liste fermée, jamais plus fort que ce qui a été lu, puis dit quelle version ou quel accès a servi et quand la vérification a eu lieu, sous la forme `vérifié en <AAAA-MM>`.

| Niveau de lecture | Couvre |
|---|---|
| texte intégral | le texte entier de la version ou de la page nommée après le niveau, avec la mention de toute partie laissée de côté dans « Non lu » |
| quelques sections | les sections, chapitres, pages ou figures indiqués dans « Parties lues », pas le texte entier |
| résumé seulement | le résumé seul, tiré de la notice ou de l'index nommé après le niveau |
| `via <source>` | la source lue au travers de ce qui est nommé (script, client ou autre publication), pas en elle-même |
| page consultée | un portail, une plateforme ou une page atteints et vérifiés, sans que leur contenu soit redérivé, sous la forme `page consultée en <AAAA-MM>` |

Un niveau « texte intégral » peut venir d'une lecture antérieure du même texte : la dernière vérification a alors rouvert les passages cités, pas le texte entier.

Deux champs suivent « Lecture ». « Parties lues » dit ce qui a été lu et « Non lu » ce qui ne l'a pas été. Les deux sont obligatoires à tous les niveaux de lecture sauf « texte intégral », où « Parties lues » est interdit et « Non lu » facultatif, sauf si une partie du texte a été laissée de côté, auquel cas il le dit. « Parties lues » reste court, se comprend seul et ne contient aucun lien : les liens restent dans « Lecture ».

Dans « Établit », chaque affirmation est suivie, entre parenthèses, de son passage, l'endroit de la source qui la porte. Une phrase dont deux affirmations viennent de deux endroits a deux passages. Les numéros de page sont ceux de la version nommée dans « Lecture ». Un passage prend l'une de ces formes :

| Origine de l'affirmation | Forme, avec un exemple |
|---|---|
| article ou rapport | (section 5.1, p. 9:8), (tableau 3), (figure 2), (résumé), (Théorème 1.2) |
| référentiel, par son critère ou sa fiche | (critère 6.1), (fiche 6.1) |
| page web sans pagination, par son titre de rubrique exact | (sous « Fleet-wide PUE ») |
| jeu de données | (colonne `PUE`), (champ `carbonIntensity`), (ligne « Total generation ») |
| résultat calculé par nous | (calculé par `scripts/x.py` à partir des colonnes `X` et `Y`) |
| source secondaire, nommée, avec son passage | (Khan et al. 2018, section 8) |
| affirmation d'absence ou sur tout le document, au seul niveau « texte intégral » | (texte entier) |
| la même affirmation à un autre niveau | (toutes les parties lues) |
| agrégat calculé depuis un tableau que nous publions | (calculé à partir de [design 05](design/05-GREENOPS-AND-CARBON-FR.md#débit-de-requêtes-derrière-le-défaut)) |
| source inaccessible ou passage introuvable | (passage non retrouvé, vérifié en 2026-12) |
| doute qui peut toucher un chiffre | (en cours de vérification, 2026-12) |

Le contrôle admet aussi page, chapitre, annexe, partie, équation et définition avec leur numéro, comme (chapitre 3), et les formes courtes pp., fig. et éq.

Hormis cette ligne sur l'agrégat, notre propre documentation et nos commentaires de code ne sont jamais un passage : ils ne montrent pas ce que dit la source.

Une entrée suit ce gabarit. Le titre est la clé auteur-année, identique dans le registre anglais et le registre français, pour que les ancres soient les mêmes dans les deux langues.

    ### Khan et al. 2018

    - **Référence :** <auteurs>, "<titre>", <venue> <volume(numéro)>, <année>. doi:<DOI> (prépublication arXiv:<id> si pertinent).
    - **Statut :** <statut de la liste ci-dessus>
    - **Lecture :** <niveau de lecture de la liste ci-dessus>, <version ou accès utilisé>, vérifié en <AAAA-MM>.
    - **Parties lues :** <ce qui a été lu ; ce champ est interdit au niveau « texte intégral »>
    - **Non lu :** <ce qui ne l'a pas été ; au niveau « texte intégral », seulement si une partie a été laissée de côté>
    - **Établit :** <une ou deux phrases fidèles à la source, chaque affirmation suivie de son passage, comme (section 5.1, p. 9:8)>
    - **Utilisée dans Perf Sentinel pour :** <lien vers la section de doc ou la constante>
    - **Ne soutient pas :** <seulement quand un usage abusif est tentant>

## Ajouter une source

1. Ajoutez l'entrée sous son domaine, avec le gabarit ci-dessus et un statut pris dans la liste.
2. Commencez la ligne « Lecture » par un niveau de lecture de la liste, puis dites quelle version ou quel accès a servi et quand. Un jeu de données lu par un script de rafraîchissement ou une API s'écrit « via <script ou API>, vérifié en <AAAA-MM> ».
3. Sauf au niveau « texte intégral », remplissez « Parties lues » et « Non lu ». « Parties lues » nomme ce qui a réellement été vu : des sections ou des pages, le résumé, les colonnes ou les champs que lit le code, les passages de la source secondaire, ou la rubrique vérifiée sur une page.
4. N'écrivez dans la ligne « Établit » rien que le lecteur n'ait vu dans la source.
5. Faites suivre chaque affirmation de « Établit » de son passage, sous l'une des formes ci-dessus. La CI vérifie que chaque phrase porte un passage bien formé. Elle ne vérifie jamais que le passage est exact, ni qu'une phrase à deux affirmations en a deux.
6. Ajoutez la même entrée, avec le même titre et les mêmes identifiants, au [registre anglais](../SOURCES.md).
7. Donnez à un nouveau chiffre du moteur sa ligne dans les deux tableaux.

`scripts/check-sources.sh` échoue quand :

- un DOI ou un identifiant arXiv cité dans `docs/` ou `crates/` manque au registre anglais
- un identifiant du registre anglais manque à ce registre

`scripts/check_sources_registry.py` échoue quand :

- une entrée omet un champ, ou porte un statut ou un niveau de lecture hors des listes fermées
- une entrée diffère de son pendant anglais par le statut, le niveau de lecture, le domaine ou la ligne « Ne soutient pas »
- une ligne du tableau [Chiffres](#chiffres) cite une ancre qui n'est celle d'aucune entrée, ou diffère de sa ligne anglaise
- une ligne marquée `vérifié` diffère de sa constante dans les sources Rust
- un domaine qui a des entrées n'a pas de ligne « Utilisé pour »
- un point de [Ce que Perf Sentinel ne prétend pas savoir](#ce-que-perf-sentinel-ne-prétend-pas-savoir) ne renvoie à aucune entrée
- un titre de domaine français n'a pas l'ancre anglaise
- une entrée lue à un autre niveau que « texte intégral » n'a pas « Parties lues » ou « Non lu », ou une entrée en texte intégral porte « Parties lues »
- une ligne « Parties lues » contient un lien, une URL, un DOI ou un identifiant arXiv
- une phrase d'« Établit » n'a pas de passage, ou une entrée qui n'est pas lue en texte intégral cite son texte entier
- une entrée diffère de son pendant anglais par son nombre de passages ou par la présence d'une ligne « Non lu »

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/diagrams/svg/sources-map_fr_dark.svg">
  <img alt="Carte des sources : les six étapes de la chaîne, de l'ingestion aux statistiques du corrélateur et du Hub, chacune reliée au domaine du registre qui la soutient et au statut que portent la plupart de ses entrées. L'énergie E et les statistiques s'appuient sur des travaux évalués par les pairs, la qualité de la détection sur des travaux évalués par les pairs consacrés au tri des alertes par les développeurs et à l'usage de l'analyse statique, l'intensité I et le PUE sur des jeux de données, le carbone embarqué M sur des normes et des guides. L'ingestion n'a pas de domaine, et les facteurs de jugement alimentent toutes les étapes sauf l'ingestion." src="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/diagrams/svg/sources-map_fr.svg">
</picture>

## Ce que Perf Sentinel ne prétend pas savoir

Aucune entrée de ce registre ne fonde les points ci-dessous, comme le dit l'entrée liée ou la ligne du tableau [Chiffres](#chiffres).

> [!NOTE]
> Un facteur pèse plus que tous les autres. Quand l'énergie d'un service n'est pas mesurée, Perf Sentinel compte chaque opération d'E/S à `ENERGY_PER_IO_OP_KWH`, 10⁻⁷ kWh (0,36 J, un serveur de 100 W à pleine charge pendant 3,6 ms), un jugement donné comme un ordre de grandeur : son facteur est ×/÷10, contre ×/÷1,05 à ×/÷1,5 pour le PUE et l'intensité du réseau électrique, si bien que le terme opérationnel d'une fenêtre non calibrée est borné à environ ×/÷10,5 ([METHODOLOGY-FR.md, bornes de carbone](METHODOLOGY-FR.md#bornes-de-carbone)). Les entrées de ce registre resserrent les autres facteurs, et aucune ne resserre celui-ci.

### Un coût énergétique mesuré par opération d'E/S

Aucune étude ne valide un coefficient d'énergie par opération : `ENERGY_PER_IO_OP_KWH` est un ordre de grandeur borné à ×/÷10 par `K_E_IO_PROXY`, ou à ×/÷2 par `K_E_IO_PROXY_CALIBRATED` une fois calibré, et [Perdigão Batista et al. 2026](#perdigão-batista-et-al-2026) ne soutient ni un tel coefficient ni son erreur.

### La précision du partage d'une mesure d'hôte

Scaphandre, Kepler et Alumet partagent la mesure RAPL d'un hôte entre processus, conteneurs ou cgroups, et Perf Sentinel partage une mesure entre les services qui la lisent selon les opérations que chacun a émises. Aucun compteur ne vérifie un tel partage : [Fieni et al. 2020](#fieni-et-al-2020) mesure son modèle par conteneur contre le seul total RAPL de l'hôte, et [Kansal et al. 2010](#kansal-et-al-2010) note qu'aucun wattmètre physique ne peut mesurer une machine virtuelle, son erreur par VM étant l'erreur du serveur divisée entre les VM.

### Un coût par verbe SQL

Les poids par verbe SQL sont une heuristique, pas des mesures de banc d'essai, et aucune source ne mesure un coût par verbe SQL : [Tsirogiannis et al. 2010](#tsirogiannis-et-al-2010) n'en mesure aucun.

### Le carbone embarqué par requête

L'allocation du carbone embarqué par requête n'a pas de source, et [Boavizta](#boavizta) ne la soutient pas. Le défaut suppose environ 8 requêtes par seconde et par serveur. [Published request rates 2010-2026](#published-request-rates-2010-2026) éclaire la largeur de sa borne, pas ce débit lui-même.

### La précision des courbes SPECpower sur un hôte cloud

Aucun chiffre de précision n'existe pour le cloud SPECpower, si bien que sa borne ×/÷2 est un jugement : [SPECpower_ssj2008 results](#specpower_ssj2008-results) ne donne aucune précision pour la courbe sur un hôte cloud donné. Une comparaison dépasse cette borne : sur la c5 de [Davy 2021](#davy-2021), le CPU et la mémoire seuls tiraient ×2,8 le chiffre de la table au repos.

### Ce que fait gagner une correction

[UNEP/SETAC 2011](#unepsetac-2011) définit l'approche attributionnelle et ne soutient pas un chiffre de ce que fait gagner une correction.

### L'énergie du réseau dans un datacenter

Les appels entre services d'une même région, un service et sa base de données compris, ne portent aucun terme de transport : Perf Sentinel n'estime pas l'énergie des commutateurs qu'ils traversent et ne leur applique aucune valeur en kWh/Go. [Mytton et al. 2024](#mytton-et-al-2024) ne soutient aucune valeur en kWh/Go, et [Sustainable Web Design v4](#sustainable-web-design-v4) couvre des réseaux entiers, réseaux d'accès compris.

### La conformité au RGESN

La correspondance entre détecteurs et critères est interprétative, et [Arcep, Arcom, ADEME 2024](#arcep-arcom-ademe-2024) ne soutient pas une affirmation de conformité.

<a id="energy-measurement-and-power-models"></a>

## Mesure de l'énergie et modèles de puissance

*Utilisé pour :* le terme d'énergie E, ses bornes et le terme de transport réseau.

### Hackenberg et al. 2015

- **Référence :** D. Hackenberg, R. Schöne, T. Ilsche, D. Molka, J. Schuchart, R. Geyer, "An Energy Efficiency Feature Survey of the Intel Haswell Processor", IEEE IPDPS Workshops (IPDPSW) 2015, p. 896-904. doi:10.1109/IPDPSW.2015.70
- **Statut :** atelier à comité de lecture
- **Lecture :** texte intégral, copie des auteurs, vérifié en 2026-12.
- **Établit :** Sur un serveur Haswell (2x Xeon E5-2680 v3) face à un analyseur étalonné de puissance en courant alternatif (section III), la puissance RAPL du package et de la DRAM suit presque parfaitement la puissance alternative (ajustement quadratique, R² > 0,9998, résidus sous 3 W, section IV et sa note 2). Avec les ventilateurs à plein régime, l'ajustement a un décalage de 225,7 W (section IV, note 2, et figure 2) : la puissance alternative vaut donc environ 2,0 fois RAPL à pleine charge et 8,0 fois au repos (figure 2b). La mesure en courant alternatif comprend aussi les ventilateurs, les pertes de l'alimentation et les régulateurs de la carte, d'où « the absolute calibration of RAPL cannot be confirmed » (section IV).
- **Utilisée dans Perf Sentinel pour :** `K_E_RAPL` dans `score/uncertainty.rs`, [ENERGY-FR.md, sources](ENERGY-FR.md#sources), [METHODOLOGY-FR.md, ancrage dans la littérature](METHODOLOGY-FR.md#ancrage-dans-la-littérature), [METHODOLOGY-FR.md, bornes de carbone](METHODOLOGY-FR.md#bornes-de-carbone), [SCHEMA-FR.md, bornes de carbone](SCHEMA-FR.md#bornes-de-carbone-v19).
- **Ne soutient pas :** un étalonnage absolu de RAPL, les processeurs AMD, une précision par service ou par requête.

### Khan et al. 2018

- **Référence :** K. N. Khan, M. Hirki, T. Niemi, J. K. Nurminen, Z. Ou, "RAPL in Action: Experiences in Using RAPL for Power Measurements", ACM TOMPECS 3(2), art. 9, 26 p., 2018. doi:10.1145/3177754
- **Statut :** revue à comité de lecture
- **Lecture :** texte intégral, PDF de l'éditeur ACM avec pagination, vérifié en 2026-12.
- **Établit :** Une corrélation de 0,99 entre la puissance package RAPL et la puissance à la prise sur une station Haswell (section 4, p. 9:7) faisant tourner Stream à plusieurs fréquences (section 5.1, p. 9:8). Sur cette station, la puissance à la prise vaut environ 1,9 à 3,6 fois celle du package sous Stream (figure 2, p. 9:9), et environ 5 fois près du repos, aux deux bouts d'une exécution (figure 4, p. 9:13). Des régressions sur RAPL prédisent la puissance IPMI d'environ 1 000 nœuds de cluster (section 5.1, p. 9:8) avec une erreur absolue moyenne en pourcentage de 1,7 à 1,8 % sur Haswell et de 4,0 à 4,3 % sur Sandy Bridge (tableau 3, p. 9:11), contre 5 à 15 % pour des modèles fondés sur les compteurs du système d'exploitation (section 5.1, p. 9:10). Les auteurs écrivent que RAPL peut donner « accurate enough results for the power consumption of a CPU or attached DRAMs » (section 8, p. 9:22).
- **Utilisée dans Perf Sentinel pour :** `K_E_REDFISH_BMC` dans `score/uncertainty.rs` (les lectures IPMI sont imprécises d'une machine à l'autre), [ENERGY-FR.md, ce que les chiffres ne sont pas](ENERGY-FR.md#ce-que-les-chiffres-ne-sont-pas), [METHODOLOGY-FR.md, ancrage dans la littérature](METHODOLOGY-FR.md#ancrage-dans-la-littérature), [METHODOLOGY-FR.md, bornes de carbone](METHODOLOGY-FR.md#bornes-de-carbone), [SCHEMA-FR.md, bornes de carbone](SCHEMA-FR.md#bornes-de-carbone-v19).
- **Ne soutient pas :** l'égalité entre RAPL et la puissance à la prise (l'ajustement demande un décalage d'environ 54 W et un retard de 10 à 24 s), les processeurs AMD, la valeur du facteur Redfish elle-même.

### Jay et al. 2023

- **Référence :** M. Jay, V. Ostapenco, L. Lefèvre, D. Trystram, A.-C. Orgerie, B. Fichel, "An experimental comparison of software-based power meters: focus on CPU and GPU", IEEE/ACM CCGrid 2023, p. 106-118. doi:10.1109/CCGrid57682.2023.00020
- **Statut :** conférence à comité de lecture
- **Lecture :** texte intégral, copie des auteurs, vérifié en 2026-12.
- **Établit :** Sur un nœud DGX-1 face à un wattmètre (section IV.A.1), les wattmètres logiciels corrèlent avec un coefficient de Pearson d'environ 0,95 (0,947 pour Scaphandre, version 0.4.1 selon la section III.A.3), avec une pente de régression de 1,17 sur les bancs CPU et 1,18 sur les bancs GPU : l'écart à la puissance à la prise n'est pas un décalage constant et doit être étudié pour chaque architecture de nœud, voire pour chaque nœud (section V.A.2). Sur les bancs CPU, ses huit GPU (section IV.A.1) sont au repos et hors de la lecture RAPL (section V.A.1), et la puissance à la prise vaut environ 5,2 à 6,1 fois RAPL en charge et 7,0 fois au repos (figure 1a).
- **Utilisée dans Perf Sentinel pour :** `K_E_RAPL` dans `score/uncertainty.rs`, [ENERGY-FR.md, sources](ENERGY-FR.md#sources), [METHODOLOGY-FR.md, ancrage dans la littérature](METHODOLOGY-FR.md#ancrage-dans-la-littérature), [METHODOLOGY-FR.md, bornes de carbone](METHODOLOGY-FR.md#bornes-de-carbone), [SCHEMA-FR.md, bornes de carbone](SCHEMA-FR.md#bornes-de-carbone-v19).
- **Ne soutient pas :** un chiffre d'erreur valable d'une architecture à l'autre, une affirmation sur Alumet.

### Schöne et al. 2021

- **Référence :** R. Schöne, T. Ilsche, M. Bielert, M. Velten, M. Schmidl, D. Hackenberg, "Energy Efficiency Aspects of the AMD Zen 2 Architecture", IEEE Cluster 2021, p. 562-571. doi:10.1109/Cluster48925.2021.00087 (prépublication arXiv:2108.00808v2).
- **Statut :** conférence à comité de lecture
- **Lecture :** texte intégral de la v2 arXiv, vérifié en 2026-12.
- **Non lu :** la version IEEE (connexion requise).
- **Établit :** Sur un serveur Zen 2 EPYC 7502 face à un analyseur de puissance externe (section IV), les valeurs RAPL d'AMD sont modélisées et non mesurées, il n'y a pas de domaine DRAM, l'énergie des accès mémoire n'est pas entièrement captée (section VII.A), et les lectures « should be considered inaccurate » (section VIII).
- **Utilisée dans Perf Sentinel pour :** la réserve AMD sur `K_E_RAPL` dans `score/uncertainty.rs`, [ENERGY-FR.md, sources](ENERGY-FR.md#sources), [METHODOLOGY-FR.md, ancrage dans la littérature](METHODOLOGY-FR.md#ancrage-dans-la-littérature).
- **Ne soutient pas :** un pourcentage d'erreur (l'article n'en publie aucun), Zen 3 ou Zen 4.

### Raffin, Trystram 2025

- **Référence :** G. Raffin, D. Trystram, "Dissecting the Software-Based Measurement of CPU Energy Consumption: A Comparative Analysis", IEEE TPDS 36(1), p. 96-107, 2025. doi:10.1109/TPDS.2024.3492336 (prépublication arXiv:2401.15985).
- **Statut :** revue à comité de lecture
- **Lecture :** texte intégral de la v2 arXiv, vérifié en 2026-12.
- **Établit :** Les pièges des lecteurs RAPL logiciels : débordements de compteurs (section III.B, p. 3), boucles de sommeil qui manquent leur fréquence cible (section III.C, p. 3), domaines incohérents entre powercap et perf-events sur AMD, corrigés dans Linux 6.6 (section III.D, p. 4). AMD Zen 1 à Zen 4 n'exposent que les domaines package et core (section III.A, p. 3). Les auteurs choisissent de ne pas évaluer à nouveau RAPL face à des mesures externes (section II, p. 2), et emploient un wattmètre externe sur des portables, pour trouver ce que couvre le domaine psys (section III.A, p. 3).
- **Utilisée dans Perf Sentinel pour :** [ENERGY-FR.md, sources](ENERGY-FR.md#sources), [METHODOLOGY-FR.md, ancrage dans la littérature](METHODOLOGY-FR.md#ancrage-dans-la-littérature), [LIMITATIONS-FR.md, limites de précision Alumet](LIMITATIONS-FR.md#limites-de-précision-alumet), [CONFIGURATION-FR.md](CONFIGURATION-FR.md), [design 05](design/05-GREENOPS-AND-CARBON-FR.md).
- **Ne soutient pas :** un classement d'`alumet_rapl` devant `scaphandre_rapl` (l'article n'évalue pas Alumet), une nouvelle comparaison de RAPL avec la puissance à la prise.

### Raffin et al. 2025

- **Référence :** G. Raffin, D. Trystram, O. Richard, "Alumet: A Modular Framework to Standardize the Measurement of Energy Consumption", atelier PECS 2025, dans Euro-Par 2025: Parallel Processing Workshops, Lecture Notes in Computer Science, p. 161-172, paru en 2026. doi:10.1007/978-3-032-19144-1_13
- **Statut :** atelier à comité de lecture
- **Lecture :** texte intégral de la copie des auteurs sur HAL ([hal-05246933](https://hal.science/hal-05246933v1), CC BY 4.0), pages numérotées de 1 à 12, ouverte dans un navigateur, vérifié en 2026-12.
- **Non lu :** la version de Springer, dont la rédaction peut différer.
- **Établit :** Alumet est un framework de mesure modulaire dont les plugins fournissent chaque source, chaque transformation et chaque sortie (section 3.4, p. 7). Son modèle d'attribution donné en exemple répartit l'énergie d'un package CPU entre les processus au prorata de leur usage du CPU, et les auteurs citent parmi ses défauts qu'il ignore la consommation au repos de la ressource, « it ignores the idle consumption » (section 4.1, p. 7-8). Les relevés de ses plugins de source étaient « coherent with the official tools » `perf`, `nvidia-smi`, `amd-smi` et `tegrastats`, sans chiffre d'erreur (section 4.3, p. 10). L'article ne rapporte aucune vérification face à un wattmètre externe (texte entier). Sur un cluster Kubernetes, la version CPU du banc HPCG a tourné en moyenne 0,32 % plus lentement avec Alumet à 1 Hz sur les deux premiers workers et 0,66 % plus lentement sur le troisième, situé sur un autre site, avec des erreurs réseau et davantage de services de Kepler, contre 1,46 % et 7,38 % avec Kepler, chart 0.5.11, à 0,033 Hz (section 4.2, p. 8-9). Aucun des deux outils n'a ralenti la version GPU (section 4.2, p. 9).
- **Utilisée dans Perf Sentinel pour :** nommer le framework derrière le backend recommandé, [ENERGY-FR.md, l'échelle de fidélité](ENERGY-FR.md#léchelle-de-fidélité).
- **Ne soutient pas :** une affirmation de précision sur Alumet face à un wattmètre, un classement de sa précision face à Kepler ou à Scaphandre, une comparaison avec Kepler 0.10 et suivants.

### Pijnacker et al. 2025

- **Référence :** B. Pijnacker, B. Setz, V. Andrikopoulos, "Container-level Energy Observability in Kubernetes Clusters", ICT4S 2025, p. 69-79. doi:10.1109/ICT4S68164.2025.00016 (prépublication arXiv:2504.10702).
- **Statut :** conférence à comité de lecture
- **Lecture :** texte intégral de la v1 arXiv, vérifié en 2026-12.
- **Non lu :** la version ICT4S.
- **Établit :** Kepler 0.7.2 prenait la puissance de la plateforme dans l'iDRAC du serveur, dont les lectures des alimentations servent aussi de référence (section III.A). Il était exact au niveau du cluster mais pas par conteneur, et les auteurs écrivent que ces erreurs « appear to be fundamental to the power allocation model used by Kepler » (section VII). Sur le seul serveur testé, sous une charge CPU artificielle (section V.C), l'énergie d'un essai entier est à moins de 1 % de la référence, mais, au fil du temps, la racine de l'erreur quadratique moyenne de la puissance est de 66,4 W, ce qu'ils attribuent surtout à des écarts de latence entre les relevés (section III.C). Ils ont choisi la 0.7.2 parce que les versions suivantes rapportaient alors des valeurs fausses au hasard (section III.A), et notent qu'un modèle de puissance Kepler sur mesure, qu'ils n'ont pas pu construire, aurait peut-être fait mieux (section V.C).
- **Utilisée dans Perf Sentinel pour :** placer `kepler_ebpf` sous les backends RAPL, [ENERGY-FR.md, l'échelle de fidélité](ENERGY-FR.md#léchelle-de-fidélité).
- **Ne soutient pas :** un chiffre d'erreur par conteneur, Kepler 0.10 et suivants (les versions que lit Perf Sentinel).

### Manoledaki, Choochotkaew 2026

- **Référence :** N. Manoledaki, S. Choochotkaew, "Kepler, re-architected: Improved power accuracy and a community call to action!", blog de la CNCF, 30 juin 2026. https://www.cncf.io/blog/2026/06/30/kepler-re-architected-improved-power-accuracy-and-a-community-call-to-action/
- **Statut :** documentation d'outil
- **Lecture :** texte intégral, vérifié en 2026-12.
- **Établit :** Depuis la réécriture, Kepler n'attribue que l'usage CPU actif à chaque charge de travail, l'attribution du repos restant à faire (sous « What's Next? A Call to Action »). Les deux expériences rapportées ont été dirigées par des contributeurs du projet (sous « Kepler, re-architected: Improved power accuracy and a community call to action! »). L'une, dirigée par une personne du CERN, compare l'ancienne et la nouvelle version en prenant l'IPMI comme référence de forme de charge (sous « Experiment 1: Comparing pre- and post-rewrite versions »). L'autre, dirigée par une personne de Red Hat, vérifie que la puissance donnée aux processus s'additionne à la puissance active du nœud (sous « Experiment 2: Negligible attribution gap »).
- **Utilisée dans Perf Sentinel pour :** les raisons actuelles de placer `kepler_ebpf` sous les backends RAPL, [ENERGY-FR.md, l'échelle de fidélité](ENERGY-FR.md#léchelle-de-fidélité), [LIMITATIONS-FR.md, limites de précision Kepler](LIMITATIONS-FR.md#limites-de-précision-kepler).
- **Ne soutient pas :** une validation indépendante de Kepler 0.10 et suivants, un chiffre de précision absolue.

### Kepler project 2026

- **Référence :** projet Kepler (CNCF sandbox), README et référence de configuration utilisateur de la version v0.12.0 (22 septembre 2026). https://github.com/sustainable-computing-io/kepler/blob/v0.12.0/README.md, https://github.com/sustainable-computing-io/kepler/blob/v0.12.0/docs/user/configuration.md
- **Statut :** documentation d'outil
- **Lecture :** texte intégral des deux pages, vérifié en 2026-12.
- **Établit :** Kepler 0.10 et suivants est une réécriture (README, sous « Major Rewrite: Kepler (0.10.0 and above) ») qui prend en charge le framework RAPL/powercap, avec une prise en charge expérimentale de hwmon, n'a besoin que d'un accès en lecture à `/proc` et `/sys` de l'hôte, et attribue la puissance « based on active CPU usage » (README, sous « What's New in the Rewrite »). `cpu.preferredMeters` vaut par défaut `rapl` puis `hwmon`, Kepler s'arrête quand tous les backends échouent (référence de configuration, sous « CPU Power Meter Selection »), et `--kube.enable` vaut `false` par défaut (référence de configuration, sous « Command-line Flags »).
- **Utilisée dans Perf Sentinel pour :** [LIMITATIONS-FR.md, limites de précision Kepler](LIMITATIONS-FR.md#limites-de-précision-kepler), la section `[green.kepler]` de [CONFIGURATION-FR.md](CONFIGURATION-FR.md).

### Guan et al. 2023

- **Référence :** X. Guan, N. Bashir, D. Irwin, P. Shenoy, "WattScope: Non-intrusive Application-level Power Disaggregation in Datacenters", IFIP Performance 2023, publié dans Performance Evaluation 162, art. 102369, 2023. doi:10.1016/j.peva.2023.102369 (prépublication arXiv:2309.12612).
- **Statut :** revue à comité de lecture
- **Lecture :** quelques sections, v1 arXiv, vérifié en 2026-12.
- **Parties lues :** les sections 2 et 3.1, avec la figure 1.
- **Non lu :** le reste de l'article, et la version parue dans Performance Evaluation.
- **Établit :** Sur un serveur classique d'un maximum de 175 W, mesuré par un wattmètre externe, RAPL ne capte que 30 à 40 % de la puissance totale du serveur, avec des erreurs de 75 à 110 W selon l'utilisation (section 2, p. 3, et figure 1, p. 4).
- **Utilisée dans Perf Sentinel pour :** [LIMITATIONS-FR.md, ce que couvre une attribution purement logicielle](LIMITATIONS-FR.md#ce-que-couvre-une-attribution-purement-logicielle), [ENERGY-FR.md, l'échelle de fidélité](ENERGY-FR.md#léchelle-de-fidélité), [METHODOLOGY-FR.md, bornes de carbone](METHODOLOGY-FR.md#bornes-de-carbone), `K_E_RAPL` et `HOST_MEASURED` dans `score/uncertainty.rs`.
- **Ne soutient pas :** une part générale de la puissance à la prise captée par RAPL.

### HM Green IT Lab jss2025

- **Référence :** Hochschule München Green IT Lab, paquet de réplication de "Evaluating attribution models and tools for software energy consumption at container, process, and transaction levels" (A. Brunnert), résultats bruts d'exécutions de septembre et octobre 2025. https://github.com/hm-green-it-lab/jss2025
- **Statut :** jeu de données
- **Lecture :** via `scripts/analyze-rapl-vs-wall.py` sur les 15 archives de résultats (78 exécutions), vérifié en 2026-12. Le serveur est nommé dans les [diapositives des auteurs à SC4RC 2026](https://indico.cern.ch/event/1526482/contributions/7027733/attachments/3268614/5838422/2026-05-06_SC4RC_How_accurate_are_current_tools_and_models_for_software_energy_estimation.pdf), pas dans le paquet.
- **Parties lues :** les relevés `rittal_*.csv` et `powercap_*.csv` et les horodatages JMeter de chaque exécution, le README du paquet, les diapositives des auteurs.
- **Non lu :** les relevés des outils d'attribution et des métriques de processus, et l'article que le paquet accompagne.
- **Établit :** La puissance à la prise d'un PDU Rittal sur les deux alimentations (colonne `Power (Watts)` de `rittal_*.csv`) et l'énergie RAPL du package (colonne `Energy (micro joules)` de `powercap_*.csv`), relevées ensemble sur un HPE ProLiant DL380 Gen10 à deux Xeon Gold 6138 (diapositives SC4RC 2026, p. 6), au repos et à quatre niveaux de charge JMeter (diapositives SC4RC 2026, p. 7). En moyenne par niveau, RAPL lit 53 % de la puissance à la prise au repos et 63 à 66 % en charge (calculé par `scripts/analyze-rapl-vs-wall.py` à partir de ces deux colonnes). Un écart à la prise vaut 1,28 fois l'écart lu par RAPL (prise = 60,2 W + 1,279 × RAPL sur les moyennes des 78 exécutions, intervalle à 95 % de la pente de 1,270 à 1,287), RAPL en lit donc environ 78 % (calculé par `scripts/analyze-rapl-vs-wall.py` à partir des deux mêmes colonnes).
- **Utilisée dans Perf Sentinel pour :** [LIMITATIONS-FR.md, ce que couvre une attribution purement logicielle](LIMITATIONS-FR.md#ce-que-couvre-une-attribution-purement-logicielle), [ENERGY-FR.md, l'échelle de fidélité](ENERGY-FR.md#léchelle-de-fidélité), [ENERGY-FR.md, ce que les chiffres ne sont pas](ENERGY-FR.md#ce-que-les-chiffres-ne-sont-pas), [METHODOLOGY-FR.md, bornes de carbone](METHODOLOGY-FR.md#bornes-de-carbone), `K_E_RAPL` et `HOST_MEASURED` dans `score/uncertainty.rs`.
- **Ne soutient pas :** un facteur RAPL vers la prise pour un autre serveur, pour AMD ou ARM, un domaine DRAM (aucun n'a été relevé), un écart à travail égal (les niveaux de charge font varier le débit de requêtes).

### Pasianotto et al. 2026

- **Référence :** I. Pasianotto, S. Cozzini, N. Tosato, "HPC infrastructure measures dataset", Zenodo, 2026, CC BY 4.0. doi:10.5281/zenodo.19468082. Décrit dans "Collecting Infrastructure-Level Measures for Energy Analysis in Modern Computing Infrastructures", SC26-W, pp. 1588-1599, doi:10.1109/SCW72768.2026.00200 (prépublication arXiv:2611.22160).
- **Statut :** jeu de données
- **Lecture :** via `scripts/analyze-rapl-vs-bmc.py` sur une journée, le 2026-03-03, des tables `turbostat` et `ipmi_power`, vérifié en 2026-12. Le matériel des nœuds vient de la table VII de la v1 arXiv.
- **Parties lues :** les colonnes de puissance de `turbostat` et d'`ipmi_power` le 2026-03-03, la description des colonnes, la section IV et le tableau VII de l'article.
- **Non lu :** les autres jours et les autres tables du jeu de données, et le reste de l'article.
- **Établit :** Des lectures RAPL à la seconde par `turbostat` et la puissance des nœuds lue par le BMC en IPMI dans le data center de production ORFEO (section IV de l'article), la puissance du nœud étant la somme des alimentations (colonne `psu_id` d'`ipmi_power`), sur des serveurs Dell à Intel Xeon Gold 6126 et 6154 et AMD EPYC 7H12 et 9374F (tableau VII de l'article). En moyenne par minute, sur les 19 nœuds dont la puissance RAPL a varié de 50 W ou plus dans la journée, un écart de puissance au BMC vaut 1,09 à 1,25 fois l'écart de puissance RAPL sur 16 nœuds (R² de 0,98 ou plus), 1,33 sur un EPYC 9374F (R² 0,77) et 0,54 sur un EPYC 7H12, et un autre EPYC 9374F ne montre aucun ajustement, avec un R² de 0,05 (calculé par `scripts/analyze-rapl-vs-bmc.py` à partir des colonnes `package_power_watt` et `ram_power_watt` de `turbostat` et `value` d'`ipmi_power`). RAPL lit 41 à 75 % de la puissance du BMC sur les nœuds EPYC 9374F, 60 à 79 % sur six nœuds EPYC 7H12 et 51 à 64 % sur les nœuds Xeon Gold (5e au 95e centile des minutes de chaque nœud, calculé par `scripts/analyze-rapl-vs-bmc.py` à partir des mêmes colonnes). Sur le septième EPYC 7H12, RAPL lit 112 à 144 % de la puissance du BMC (calculé par `scripts/analyze-rapl-vs-bmc.py` à partir des mêmes colonnes).
- **Utilisée dans Perf Sentinel pour :** [LIMITATIONS-FR.md, ce que couvre une attribution purement logicielle](LIMITATIONS-FR.md#ce-que-couvre-une-attribution-purement-logicielle), [ENERGY-FR.md, l'échelle de fidélité](ENERGY-FR.md#léchelle-de-fidélité), [METHODOLOGY-FR.md, bornes de carbone](METHODOLOGY-FR.md#bornes-de-carbone), `K_E_RAPL` et `HOST_MEASURED` dans `score/uncertainty.rs`.
- **Ne soutient pas :** une référence au wattmètre (la référence est le BMC), un RAPL mesuré sur AMD (il est modélisé), ARM, les nœuds GPU, plus d'une journée.

### McCullough et al. 2011

- **Référence :** J. C. McCullough, Y. Agarwal, J. Chandrashekar, S. Kuppuswamy, A. C. Snoeren, R. K. Gupta, "Evaluating the Effectiveness of Model-Based Power Characterization", USENIX ATC 2011. https://www.usenix.org/legacy/event/atc11/tech/final_files/McCullough.pdf
- **Statut :** conférence à comité de lecture
- **Lecture :** quelques sections, PDF final du site USENIX, vérifié en 2026-12.
- **Parties lues :** le résumé, les sections 1, 5.2, 6, 7 et 8, et les figures 3 à 9.
- **Non lu :** les sections 2 à 4, et la section 5 sauf 5.2 (travaux antérieurs, caractérisation de la puissance, modélisation, plateforme et bancs).
- **Établit :** Des modèles de puissance du système entier, entraînés et testés sur deux moitiés des données des mêmes bancs (section 5.2, p. 8), atteignent 1 à 3 % d'erreur relative moyenne sur un seul cœur et 2 à 6 % sur des bancs multicœurs (section 1, p. 2, figures 3 et 6). Sur les bancs multicœurs, les modèles linéaires d'un sous-système comme le CPU se trompent de 10 à 14 % en moyenne et jusqu'à 150 % sur certaines charges de travail (section 1, p. 2, figure 7, p. 11). Deux processeurs Core i5-540M identiques diffèrent d'environ 11 % en puissance CPU (section 7.1, p. 12, figure 9), ce qui « fundamentally bounds » la précision des modèles (section 1, p. 2).
- **Utilisée dans Perf Sentinel pour :** `K_E_RAPL`, `K_E_CLOUD_SPECPOWER` et `HOST_MODELED` dans `score/uncertainty.rs`, [SCHEMA-FR.md, bornes de carbone](SCHEMA-FR.md#bornes-de-carbone-v19).
- **Ne soutient pas :** un facteur pour des courbes SPECpower non étalonnées sur des hôtes cloud, un chiffre par requête.

### Moawad et al. 2026

- **Référence :** Y. Moawad, K. West, V. Bountris, P. Thamm, Y. Elkhatib, L. Thamsen, "How Accurately Can the Energy Use of Spark Applications Be Estimated Based on Resource Utilisation?", 2026. arXiv:2608.09359
- **Statut :** prépublication non relue
- **Lecture :** texte intégral de la v1 arXiv, vérifié en 2026-12.
- **Établit :** Face à l'énergie RAPL du package et de la DRAM pour Spark sur Kubernetes (section 3.5, p. 4), des modèles linéaires d'utilisation, étalonnés avec les services Kubernetes actifs, sous-estiment l'énergie du package de 16 à 30 % (tableau 2, p. 6), avec des écarts-types entre charges de travail de 11 à 16 points (section 5, p. 5, et tableau 2). Étalonnés avec ces services arrêtés, ils la sous-estiment de 21 à 40 % (tableau 5, p. 9). Le coefficient mémoire de Cloud Carbon Footprint se trompe d'environ -1,5 % sur du bare metal AWS et de +55 % sur un cluster sur site, avec des écarts-types de 9 et 24 points (tableau 3, p. 7).
- **Utilisée dans Perf Sentinel pour :** `K_E_IO_PROXY`, `K_E_CLOUD_SPECPOWER` et `HOST_MODELED` dans `score/uncertainty.rs`, [SCHEMA-FR.md, bornes de carbone](SCHEMA-FR.md#bornes-de-carbone-v19), [METHODOLOGY-FR.md, bornes de carbone](METHODOLOGY-FR.md#bornes-de-carbone).
- **Ne soutient pas :** une erreur par rapport à la puissance à la prise (la référence est RAPL), un coefficient par opération I/O.

### Perdigão Batista et al. 2026

- **Référence :** C. Perdigão Batista, D. Conan, S. Chabridon, "Spanergy: Energy-Aware Distributed Tracing for Microservices", IEEE CCGrid 2026, p. 276-286. doi:10.1109/CCGrid68966.2026.00036 (prépublication arXiv:2607.24902).
- **Statut :** conférence à comité de lecture
- **Lecture :** texte intégral de la v1 arXiv, vérifié en 2026-12.
- **Non lu :** la version CCGrid.
- **Établit :** Spanergy attribue aux spans d'une trace la puissance mesurée de chaque microservice (section IV-B). Sa validation vérifie la conservation de l'énergie (section V-D), pas un compteur indépendant par requête (texte entier), et sur une exécution représentative les signaux de sa matrice de corrélation corrèlent avec le wattmètre à r = 0,32 à 0,61 (section V-F, figure 7). L'activation du tracing OpenTelemetry a « increased total experiment energy by 59.1% » (résumé), soit un surcoût relatif de 0,591 (IC à 95 % de 0,567 à 0,616, section V-F). Ce chiffre vaut pour l'OpenTelemetry Demo sous une charge Locust fixe de 6 410 requêtes (section V-A), chaque trace étant gardée (« this study does not apply any sampling », section V-G) et l'énergie prise comme la puissance CPU par processus issue de RAPL via Scaphandre (section V-C). Sans tracing, les services de la démo consomment au total 175 J d'énergie CPU par essai (figure 8).
- **Utilisée dans Perf Sentinel pour :** `K_E_IO_PROXY` dans `score/uncertainty.rs`, [SCHEMA-FR.md, bornes de carbone](SCHEMA-FR.md#bornes-de-carbone-v19), [METHODOLOGY-FR.md, bornes de carbone](METHODOLOGY-FR.md#bornes-de-carbone), [LIMITATIONS-FR.md, surcoût du traçage](LIMITATIONS-FR.md#surcoût-du-traçage), [LIMITATIONS-FR.md, incertitude](LIMITATIONS-FR.md#incertitude--bornes-dérivées-terme-à-terme).
- **Ne soutient pas :** un coefficient d'énergie par opération ni son erreur, un surcoût du traçage avec échantillonnage ou pour un hôte entier.

### Fieni et al. 2020

- **Référence :** G. Fieni, R. Rouvoy, L. Seinturier, "SmartWatts: Self-Calibrating Software-Defined Power Meter for Containers", IEEE/ACM CCGrid 2020, p. 479-488. doi:10.1109/CCGrid49817.2020.00-45 (prépublication arXiv:2001.02505).
- **Statut :** conférence à comité de lecture
- **Lecture :** texte intégral de la v1 arXiv, vérifié en 2026-12.
- **Non lu :** la version CCGrid.
- **Établit :** Les auteurs écrivent que SmartWatts « can ensure accurate real-time power estimations » avec « less than 3.5 % of error on average, at a frequency of 2 Hz », « at the granularity of processes, containers and virtual machines » (section I, p. 1). Les 3,5 % ne figurent nulle part ailleurs dans l'article (texte entier). Les résultats, obtenus sur un seul serveur (section V-A, p. 6), donnent l'erreur en watts, par socket et pas par conteneur : 3,3 W en moyenne pour le package CPU, et jusqu'à 124 W (tableau I, p. 8), atteints au démarrage du capteur (section V-B, p. 7). La référence est RAPL : « The first line (rapl) refers to the ground truth power measurements we sample for the PKG and the DRAM » (section V-B, p. 6). L'intervalle de confiance de chaque conteneur s'obtient « by scaling down the observed global error » (section III-F, p. 4).
- **Utilisée dans Perf Sentinel pour :** [Ce que Perf Sentinel ne prétend pas savoir, la précision du partage d'une mesure d'hôte](#la-précision-du-partage-dune-mesure-dhôte).
- **Ne soutient pas :** une erreur par conteneur mesurée contre un compteur indépendant, une erreur par rapport à la puissance à la prise.

### Kansal et al. 2010

- **Référence :** A. Kansal, F. Zhao, J. Liu, N. Kothari, A. A. Bhattacharya, "Virtual Machine Power Metering and Provisioning", ACM SoCC 2010, p. 39-50. doi:10.1145/1807128.1807136
- **Statut :** conférence à comité de lecture
- **Lecture :** texte intégral de la copie d'auteur hébergée par Microsoft Research, vérifié en 2026-12.
- **Établit :** Pour Joulemeter, « no physical power meter can be connected to a VM » : « Only the total physical server power can be measured » (section 6.3). L'erreur par VM de 0,4 W à 2,4 W est déduite, pas mesurée, en « equally dividing the total error by the number of VMs » à partir de l'erreur de ses modèles affinés sur le serveur entier, 1,6 W à 4,8 W (section 6.3).
- **Utilisée dans Perf Sentinel pour :** [Ce que Perf Sentinel ne prétend pas savoir, la précision du partage d'une mesure d'hôte](#la-précision-du-partage-dune-mesure-dhôte).
- **Ne soutient pas :** une erreur mesurée par VM ou par service.

### Fan et al. 2007

- **Référence :** X. Fan, W.-D. Weber, L. A. Barroso, "Power provisioning for a warehouse-sized computer", ISCA 2007, p. 13-23. doi:10.1145/1250662.1250665
- **Statut :** conférence à comité de lecture
- **Lecture :** quelques sections, copie hébergée par Google, vérifié en 2026-12.
- **Parties lues :** sections 2, 3 et 5 (provisionnement, estimation et économies de puissance), avec les figures 2 et 3.
- **Non lu :** sections 1, 4, 6, 7 et 8 (introduction, caractérisation de la puissance consommée, stratégies de provisionnement, travaux connexes, conclusions).
- **Établit :** Le modèle de puissance par l'utilisation P = P_idle + (P_busy - P_idle)(2u - u^r), où u est l'utilisation moyenne du CPU et r un paramètre ajusté à chaque classe de machines, 1,4 dans l'exemple de l'article (section 3.2 et figure 2). Au niveau d'une unité de distribution de quelques centaines de serveurs, une fois un décalage fixe retiré, l'erreur du modèle reste sous 1 % (section 3.2).
- **Utilisée dans Perf Sentinel pour :** la courbe de puissance du schéma `attributed-vs-saved` (`docs/diagrams/src/build/d_attributed.py`), montré dans [ENERGY-FR.md](ENERGY-FR.md#ce-que-les-chiffres-ne-sont-pas) et [METHODOLOGY-FR.md](METHODOLOGY-FR.md#lénergie-évitable-est-une-part-attributionnelle).
- **Ne soutient pas :** une précision par machine ou par requête (le 1 % est un agrégat, décalage retiré).

### Barroso, Hölzle 2007

- **Référence :** L. A. Barroso, U. Hölzle, "The Case for Energy-Proportional Computing", IEEE Computer 40(12), p. 33-37, 2007. doi:10.1109/MC.2007.443
- **Statut :** rapport d'industrie
- **Lecture :** texte intégral, copie hébergée par Google, vérifié en 2026-12. L'article est un dossier de couverture du magazine, écrit par deux ingénieurs de Google, et la relecture qu'il a reçue n'a pas pu être confirmée.
- **Établit :** Les serveurs tournent la plupart du temps entre 10 et 50 % de leur utilisation maximale (p. 34, et figure 1), et un serveur efficace de 2007 « still consumes about half its full power when doing virtually no work » (p. 35, et figure 2).
- **Utilisée dans Perf Sentinel pour :** [METHODOLOGY-FR.md, l'énergie évitable est une part attributionnelle](METHODOLOGY-FR.md#lénergie-évitable-est-une-part-attributionnelle), [ENERGY-FR.md, ce que les chiffres ne sont pas](ENERGY-FR.md#ce-que-les-chiffres-ne-sont-pas), [LIMITATIONS-FR.md](LIMITATIONS-FR.md#lévitable-est-une-part-attributionnelle-pas-une-économie).
- **Ne soutient pas :** la part du repos sur les serveurs actuels.

### Tröpgen et al. 2024

- **Référence :** H. Tröpgen, R. Schöne, T. Ilsche, D. Hackenberg, "16 Years of SPEC Power: An Analysis of x86 Energy Efficiency Trends", IEEE CLUSTER Workshops 2024, p. 76-80. doi:10.1109/CLUSTERWorkshops61563.2024.00020 (prépublication arXiv:2411.07062).
- **Statut :** atelier à comité de lecture
- **Lecture :** texte intégral de la v1 arXiv, vérifié en 2026-12.
- **Non lu :** la version IEEE.
- **Établit :** Sur les 676 résultats SPECpower_ssj2008 gardés après filtrage, datés par la disponibilité du matériel (section II), la consommation moyenne annuelle au repos actif est passée de 70,1 % de la puissance à pleine charge en 2006 à 15,7 % en 2017, puis est remontée à 25,7 % en 2024 (section IV).
- **Utilisée dans Perf Sentinel pour :** [METHODOLOGY-FR.md, l'énergie évitable est une part attributionnelle](METHODOLOGY-FR.md#lénergie-évitable-est-une-part-attributionnelle), [ENERGY-FR.md, ce que les chiffres ne sont pas](ENERGY-FR.md#ce-que-les-chiffres-ne-sont-pas), le schéma `attributed-vs-saved`.
- **Ne soutient pas :** le parc installé (les soumissions SPEC sont autosélectionnées).

### Shen et al. 2013

- **Référence :** K. Shen, A. Shriraman, S. Dwarkadas, X. Zhang, Z. Chen, "Power Containers: An OS Facility for Fine-Grained Power and Energy Management on Multicore Servers", ASPLOS 2013, p. 65-76. doi:10.1145/2451116.2451124
- **Statut :** conférence à comité de lecture
- **Lecture :** texte intégral, copie d'auteur hébergée par l'université de Rochester, vérifié en 2026-12.
- **Établit :** La comptabilité de puissance par requête n'attribue aux requêtes que la puissance active, soit la totale moins le repos (section 3.1), et traite la puissance au repos comme une constante (section 4). Les auteurs annoncent « no more than 11% errors » (résumé), d'après une validation indirecte, une validation directe par requête n'étant pas faisable (section 4.2). Elle compare l'énergie de toutes les requêtes, divisée par la durée, à la puissance active mesurée du système (section 4.2). Son erreur maximale, selon la machine, est de 6 à 9 % quand des mesures en ligne réétalonnent le modèle, de 13 à 35 % quand elles ne le font pas, et de 20 à 41 % quand le modèle néglige aussi la puissance partagée de la puce (section 4.2). La puissance prédite pour de nouveaux mélanges de requêtes se trompe d'au plus 11 % (section 4.2), sur une seule de ces trois machines (figure 10).
- **Utilisée dans Perf Sentinel pour :** [METHODOLOGY-FR.md, l'énergie évitable est une part attributionnelle](METHODOLOGY-FR.md#lénergie-évitable-est-une-part-attributionnelle).
- **Ne soutient pas :** la taille de la puissance au repos sur d'autres matériels.

### Mytton et al. 2024

- **Référence :** D. Mytton, D. Lundén, J. Malmodin, "Network energy use not directly proportional to data volume: The power model approach for more reliable network energy consumption calculations", Journal of Industrial Ecology 28(4), p. 966-980, 2024. doi:10.1111/jiec.13512
- **Statut :** revue à comité de lecture
- **Lecture :** texte intégral de la version publiée (CC BY), depuis la copie du dépôt de l'université d'Oxford, numérotée de 1 à 15, vérifié en 2026-12. Le site de l'éditeur répond HTTP 403 aux récupérations automatisées.
- **Non lu :** les informations complémentaires.
- **Établit :** L'énergie du réseau n'est pas directement proportionnelle au volume de données (section 7, p. 13), si bien que de simples calculs d'intensité énergétique en kWh par gigaoctet sont « insufficient for accurately estimating real-world network energy consumption », et les auteurs proposent à la place une approche par modèle de puissance (résumé). « Network data volumes can easily increase by 10 or 100 times without the power going up more than 10% » (section 4, p. 5), et une moyenne en kWh/Go « implies a simple linear power model which starts at zero power for zero data » (section 4, p. 6) : de tels chiffres sont « useful only for retrospective analysis where total data transfer and total energy consumption are known » (section 7, p. 12). Le cœur de réseau des lignes fixes est modélisé comme « a fixed, baseline power of 1.5 W plus a variable 0.03 W per megabit per second of installed capacity » (section 5.1, p. 9), d'après des équipements de 2010-2015 (section 6.1, p. 12). Dans son exemple chiffré, une heure de vidéo à 4 Mbps sur une ligne fixe tire 18,2 W, équipement du client compris (section 5.5.1, p. 10), dont 18 W tirés « regardless of usage », et la session « caused an additional 0.2 W (the marginal impact) » (section 5.5.1, p. 11). Cet exemple applique les 0,03 W aux 4 Mbps utilisés, pas aux 100 Mbps installés (section 5.5.1, p. 10). L'accès mobile garde lui aussi une puissance de base, 70 à 90 % de l'énergie en 4G, mais la 5G, avec son mode veille, est « more proportional to usage » (tableau 1, p. 4). Les moyennes publiées par des opérateurs vont de 0,39 kWh/Go en 2015 à 0,07 en 2020 chez Telefónica, qui a un réseau mobile important (tableau 2 et section 4.1, p. 7), et de 2,2 en 2014 à 0,3 en 2019 chez Sprint (section 4.1, p. 8), et les auteurs ne savent pas si leurs périmètres concordent (section 4.1, p. 7). Les auteurs écrivent qu'ils ne proposent rien sur les centres de données : « not proposing anything related to data centers » (section 5.5.2, p. 11).
- **Utilisée dans Perf Sentinel pour :** le statut directionnel du terme de transport, la limite de sa borne haute, [LIMITATIONS-FR.md, énergie de transport réseau](LIMITATIONS-FR.md#énergie-de-transport-réseau), [METHODOLOGY-FR.md, bornes de carbone](METHODOLOGY-FR.md#bornes-de-carbone), [design 05, énergie de transport réseau](design/05-GREENOPS-AND-CARBON-FR.md#énergie-de-transport-réseau).
- **Ne soutient pas :** une valeur en kWh/Go pour le terme de transport.

### Aslan et al. 2018

- **Référence :** J. Aslan, K. Mayers, J. G. Koomey, C. France, "Electricity Intensity of Internet Data Transmission: Untangling the Estimates", Journal of Industrial Ecology 22(4), p. 785-798, 2018. doi:10.1111/jiec.12630
- **Statut :** revue à comité de lecture
- **Lecture :** texte intégral (CC BY 4.0), notice plein texte Europe PMC PMC13070060, vérifié en 2026-12.
- **Non lu :** les informations complémentaires.
- **Établit :** Les estimations publiées pour 2000 à 2015 « vary up to 5 orders of magnitude » (sous « Introduction »). « Differences in system boundary, assumptions used, and year to which the data apply significantly affect such estimates », tandis que la « methodology used is not a major source of error » (résumé). Sur un périmètre commun, cœur IP et réseaux d'accès (sous « Methodology »), « excluding data centers and edge devices » (sous « Number of Hops »), l'article estime 0,06 kWh/Go pour 2015 pour les réseaux fixes (résumé), en actualisant une estimation de 2012 pour le réseau de BT au Royaume-Uni (sous « Discussion »). Une autre étude qui satisfait ses critères donne 0,023 kWh/Go pour la même année, en Suède (sous « Number of Hops », et tableau 3). Dans les pays développés, l'intensité des réseaux fixes a « decreased by half approximately every 2 years since 2000 » (résumé). Ce sont des moyennes, « rather than specific or marginal estimates » (sous « Introduction »).
- **Utilisée dans Perf Sentinel pour :** la largeur de la fourchette du transport, [LIMITATIONS-FR.md, énergie de transport réseau](LIMITATIONS-FR.md#énergie-de-transport-réseau).
- **Ne soutient pas :** une valeur par Go pour le trafic entre datacenters ou dans un datacenter, une valeur marginale, une valeur postérieure à 2015.

### Sustainable Web Design v4

- **Référence :** Sustainable Web Design, "Estimating Digital Emissions", Sustainable Web Design Model version 4, par Wholegrain Digital, Mightybytes, Footsprint, EcoPing et la Green Web Foundation. https://sustainablewebdesign.org/estimating-digital-emissions/
- **Statut :** documentation d'outil
- **Lecture :** texte intégral de la page de méthodologie, vérifié en 2026-12.
- **Établit :** La version 4 attribue aux réseaux une intensité énergétique opérationnelle de 0,059 kWh/Go, contre 0,055 pour les centres de données et 0,080 pour les terminaux (sous « Operational emissions »), et une intensité embarquée de 0,013 kWh/Go, contre 0,012 et 0,081 (sous « Embodied emissions »).
- **Utilisée dans Perf Sentinel pour :** `NETWORK_ENERGY_PER_BYTE_KWH_HIGH` dans `score/carbon.rs`, le côté haut de la ligne `transport` de `FACTOR_TABLE` (`sourced`), [SCHEMA-FR.md, bornes de carbone](SCHEMA-FR.md#bornes-de-carbone-v19), [LIMITATIONS-FR.md, énergie de transport réseau](LIMITATIONS-FR.md#énergie-de-transport-réseau).
- **Ne soutient pas :** le seul trafic serveur entre régions (le chiffre couvre les réseaux entiers, réseaux d'accès compris).

### Cloud Carbon Footprint 2026

- **Référence :** Cloud Carbon Footprint, "Methodology", projet open source soutenu par Thoughtworks Inc. https://www.cloudcarbonfootprint.org/docs/methodology
- **Statut :** documentation d'outil
- **Lecture :** texte intégral, vérifié en 2026-12.
- **Établit :** CCF s'appuie sur Cloud Jewels d'Etsy (sous « Summary ») et estime l'énergie de calcul à partir de l'utilisation, entre des puissances minimale et maximale par vCPU tirées de SPECpower (sous « Compute »). Il emploie des « point estimates without confidence intervals » et ajoute « we cannot guarantee their accuracy » (sous « Summary »). Son coefficient réseau vaut 0,001 kWh/Gb dans le corps du texte (sous « Chosen coefficient », dans la partie réseau) et figure en kilowattheures par gigaoctet dans son annexe (sous « Appendix I: Energy Coefficients: »).
- **Utilisée dans Perf Sentinel pour :** `NETWORK_ENERGY_PER_BYTE_KWH_LOW` dans `score/carbon.rs` (appliqué par gigaoctet), le côté bas de la ligne `transport` de `FACTOR_TABLE`, la méthode `cloud_specpower`, [LIMITATIONS-FR.md, limites de précision du cloud SPECpower](LIMITATIONS-FR.md#limites-de-précision-du-cloud-specpower), [METHODOLOGY-FR.md](METHODOLOGY-FR.md#introduction--énergie-et-sci-v10), [design 05](design/05-GREENOPS-AND-CARBON-FR.md#énergie-de-transport-réseau).
- **Ne soutient pas :** un chiffre de précision.

### Cloud Carbon Footprint coefficients 2026

- **Référence :** `cloud-carbon-footprint/ccf-coefficients`, `coefficients-{aws,gcp,azure}-use.csv`, instantané du 24 avril 2026. https://github.com/cloud-carbon-footprint/ccf-coefficients
- **Statut :** jeu de données
- **Lecture :** via `scripts/refresh-instance-power.py`, vérifié en 2026-12.
- **Parties lues :** les colonnes `Architecture`, `Min Watts` et `Max Watts` des fichiers AWS, GCP et Azure, et le code qui les calcule.
- **Non lu :** la colonne `GB/Chip`, les listes d'instances, les fichiers d'émissions embarquées.
- **Établit :** Les puissances au repos et maximale par microarchitecture de processeur et par fournisseur cloud (colonnes `Architecture`, `Min Watts` et `Max Watts`). Elles font la moyenne de la puissance de serveurs SPECpower divisée par leurs threads matériels (fichier `ccfcoef/specpower.py`), un terme de mémoire étant retiré au maximum sur GCP (fichier `ccfcoef/gcp/coefficients.py`), et s'appliquent par vCPU (Cloud Carbon Footprint 2026, sous « Compute »).
- **Utilisée dans Perf Sentinel pour :** la table cloud SPECpower embarquée (`score/cloud_energy/table_data.rs`, `SPECPOWER_VINTAGE`), [INSTANCE-TYPES-FR.md](INSTANCE-TYPES-FR.md), [LIMITATIONS-FR.md, limites de précision du cloud SPECpower](LIMITATIONS-FR.md#limites-de-précision-du-cloud-specpower).
- **Ne soutient pas :** les instances burstables, une majoration mémoire (CCF n'en publie aucune).

### SPECpower_ssj2008 results

- **Référence :** Standard Performance Evaluation Corporation (SPEC), résultats publiés de SPECpower_ssj2008. https://www.spec.org/power_ssj2008/results/
- **Statut :** jeu de données
- **Lecture :** via les coefficients de Cloud Carbon Footprint, qui en dérivent, tableau de tous les résultats et un rapport ouverts (xFusion FusionServer 2288 V8, janvier 2026), vérifié en 2026-12.
- **Parties lues :** en-têtes et premières lignes du tableau de tous les résultats, résumé des résultats et appareils de mesure d'un rapport.
- **Non lu :** le reste de ce rapport, les autres rapports et la documentation du banc d'essai.
- **Établit :** La puissance mesurée des serveurs à des niveaux de charge allant du repos actif à la pleine charge (colonnes `Target Load` et `Average Active Power (W)` d'un rapport), pour chaque système soumis (colonnes `avg. watts @ 100%` et `avg. watts @ active idle` du tableau de tous les résultats).
- **Utilisée dans Perf Sentinel pour :** les courbes de puissance des serveurs derrière les coefficients de Cloud Carbon Footprint et la méthode `cloud_specpower`, [METHODOLOGY-FR.md](METHODOLOGY-FR.md#introduction--énergie-et-sci-v10), [ENERGY-FR.md, sources](ENERGY-FR.md#sources).
- **Ne soutient pas :** la précision de la courbe sur un hôte cloud donné (aucune source n'en donne).

### Etsy 2020

- **Référence :** Etsy, "Cloud Jewels: Estimating kWh in the Cloud", blog Code as Craft, 23 avril 2020. https://codeascraft.com/2020/04/23/cloud-jewels-estimating-kwh-in-the-cloud/
- **Statut :** rapport d'industrie
- **Lecture :** texte intégral du billet, ouvert dans un navigateur à son adresse actuelle sur etsy.com, vérifié en 2026-12. Le site répond HTTP 403 aux récupérations automatisées.
- **Établit :** Cloud Jewels est un jeu de facteurs de conversion qu'Etsy a créé pour traduire l'usage du cloud en énergie approximative (sous « Cloud Jewels: Estimating kWh in the Cloud »). Son estimation d'un serveur va d'une puissance minimale à une puissance maximale en proportion de l'utilisation moyenne du CPU (sous « Server wattage estimate »). Cloud Carbon Footprint s'appuie dessus (Cloud Carbon Footprint 2026, sous « Summary ») et suit sa formule de calcul (Cloud Carbon Footprint 2026, sous « Compute »).
- **Utilisée dans Perf Sentinel pour :** l'origine de l'interpolation `cloud_specpower`, [LIMITATIONS-FR.md, limites de précision du cloud SPECpower](LIMITATIONS-FR.md#limites-de-précision-du-cloud-specpower).
- **Ne soutient pas :** un chiffre de précision.

### Davy 2021

- **Référence :** B. Davy (Teads), "Estimating AWS EC2 Instances Power Consumption", 30 mars 2021, blog Teads Engineering, republié par l'auteur sur The Stack. https://thestack.technology/power-consumption-of-aws-ec2-instances/
- **Statut :** rapport d'industrie
- **Lecture :** texte intégral de la republication sur The Stack (mise à jour du 4 avril 2025), vérifié en 2026-12.
- **Non lu :** l'original sur Medium, qui répond HTTP 403 aux récupérations automatisées.
- **Établit :** À partir d'instances bare metal d'AWS mesurées avec RAPL (section 3.1), que l'auteur dit « not as accurate as a power analyzer » (section 4.4), Teads écrit que « if our measurements are not too wrong it means that using SPECpower data for the c5 would greatly underestimate actual power consumption » (section 4.4). L'auteur donne trois raisons possibles à cet écart : des machines SPECpower dont les processeurs ne correspondent pas exactement, des outils de mesure biaisés et des tests de charge trop courts (section 4.4). Dans un test de charge du CPU, le CPU et la mémoire de la c5.metal, qui a 96 vCPU, tirent 187 W au repos, 271 W à 20 % de charge, 338 W à 50 % et 480 W à pleine charge (section 4.1). À pleine charge dans le même test, ceux de la m5.metal et de la r5.metal tirent 398 W et 578 W (section 4.3). Le tableau par vCPU de l'article va de 2,0 W au repos à 5,7 W à pleine charge sur c5, de 2,1 à 5,4 W sur m5 et de 3,2 à 7,2 W sur r5 (section 4.5), en ligne droite du repos à la moyenne de quatre tests à 100 %, AVX-512 et mémoire compris (sections 4.3 et 4.4).
- **Utilisée dans Perf Sentinel pour :** [LIMITATIONS-FR.md, limites de précision du cloud SPECpower](LIMITATIONS-FR.md#limites-de-précision-du-cloud-specpower), [METHODOLOGY-FR.md, bornes de carbone](METHODOLOGY-FR.md#bornes-de-carbone).
- **Ne soutient pas :** une correction étalonnée des chiffres SPECpower.

<a id="grid-carbon-intensity-pue-and-grid-data"></a>

## Intensité carbone du réseau, PUE et données du réseau électrique

*Utilisé pour :* l'intensité du réseau I, le PUE et leurs bornes.

### Miller et al. 2022

- **Référence :** G. J. Miller, K. Novan, A. Jenn, "Hourly accounting of carbon emissions from electricity consumption", Environmental Research Letters 17(4), art. 044073, 2022. doi:10.1088/1748-9326/ac6147
- **Statut :** revue à comité de lecture
- **Lecture :** texte intégral de la page de l'éditeur (CC BY 4.0), vérifié en 2026-12.
- **Non lu :** les équations, affichées en images, les figures 1 et 4 au-delà de leurs légendes, et les informations complémentaires, sauf les résultats des régions écartées de la figure 2.
- **Établit :** Face à une comptabilité horaire, une comptabilité en moyenne annuelle « can over- or under-estimate carbon inventories as much as 35% » dans certains contextes, sans biais notable dans d'autres (résumé). Sur deux réseaux entièrement hydrauliques de l'État de Washington, écartés de la figure 2 pour la lisibilité, le biais va de -29 % à +182 % (figure 2, légende, et figure S8 des informations complémentaires), alors que le texte de ces informations dit de 20 à 106 % (sous « Results for regions omitted from the main text (CHPD and DOPD) »). Les centres de données de Californie sont surestimés de 0,5 à 8 % (section 4.2). Dans la plupart des cas, des moyennes mensuelles ne réduisent pas sensiblement ce biais (résumé). Des moyennes par mois et par heure du jour le réduisent sensiblement, sans l'éliminer (section 4.3).
- **Utilisée dans Perf Sentinel pour :** `K_I_REAL_TIME`, `K_I_HOURLY_PROFILE` et `K_I_ANNUAL_TABLE` dans `score/uncertainty.rs`, [LIMITATIONS-FR.md, profils carbone horaires](LIMITATIONS-FR.md#profils-carbone-horaires), [SCHEMA-FR.md, bornes de carbone](SCHEMA-FR.md#bornes-de-carbone-v19).
- **Ne soutient pas :** le gain des profils journaliers moyens embarqués (une analogie, comme le disent les docs), la région derrière les 35 %.

### Tranberg et al. 2019

- **Référence :** B. Tranberg, O. Corradi, B. Lajoie, T. Gibon, I. Staffell, G. B. Andresen, "Real-time carbon accounting method for the European electricity markets", Energy Strategy Reviews 26, art. 100367, 2019. doi:10.1016/j.esr.2019.100367 (prépublication arXiv:1812.06679).
- **Statut :** revue à comité de lecture
- **Lecture :** texte intégral de la prépublication (arXiv v3) et de ses annexes, vérifié en 2026-12.
- **Non lu :** la version publiée dans Energy Strategy Reviews.
- **Établit :** Un traçage horaire des flux sur des zones européennes en 2017 trouve des écarts importants entre intensités de production et de consommation (résumé). Entre moyennes annuelles, l'écart va jusqu'à environ x1,8, en Autriche, avec 136 kgCO2eq/MWh pour la production contre 248 pour la consommation (tableau 4 des annexes, p. 14). Dans le même tableau (tableau 4 des annexes, p. 14), les deux moyennes annuelles restent à 10 % près en Espagne (340 contre 327), en Finlande (191 contre 174), en France (76 contre 82) et en Hongrie (439 contre 447).
- **Utilisée dans Perf Sentinel pour :** `K_I_REAL_TIME` et `K_I_ANNUAL_TABLE` dans `score/uncertainty.rs`, et l'écart que ce dernier dit ne pas couvrir, [METHODOLOGY-FR.md, CO2 opérationnel](METHODOLOGY-FR.md#co2-opérationnel), [SCHEMA-FR.md, bornes de carbone](SCHEMA-FR.md#bornes-de-carbone-v19).
- **Ne soutient pas :** une borne sur l'écart entre les valeurs d'Ember et d'Electricity Maps.

### Ember 2025

- **Référence :** Ember, données électriques annuelles, publication mondiale de la production (une ligne par pays, année et source), CC BY 4.0. https://ember-energy.org/data/
- **Statut :** jeu de données
- **Lecture :** via `scripts/refresh-carbon-data.py`, rafraîchi le 2026-12-09, avec la [méthodologie](https://files.ember-energy.org/public-downloads/ember_electricity_data_methodology.pdf) d'Ember, vérifié en 2026-12.
- **Parties lues :** colonnes `ISO 3 code`, `Year`, `Electricity source`, `Emissions intensity (gCO2e/kWh)`, méthodologie p. 15 et 16.
- **Non lu :** les autres colonnes, et le reste de la méthodologie, notes par pays comprises.
- **Établit :** L'intensité d'émissions de l'électricité par pays, en gCO2e/kWh, dernière année disponible pour chaque pays (colonnes `Emissions intensity (gCO2e/kWh)` et `Year`, ligne « Total generation »). Elle est fondée sur la production : les émissions sont la production multipliée par des facteurs d'émission (méthodologie, p. 15). Les chiffres « aim to include full lifecycle emissions » (méthodologie, p. 15).
- **Utilisée dans Perf Sentinel pour :** les lignes nationales de la table annuelle (`score/carbon_data.rs`, `CARBON_TABLE_VINTAGE` = `ember-2025`) et les niveaux des profils horaires, [METHODOLOGY-FR.md, CO2 opérationnel](METHODOLOGY-FR.md#co2-opérationnel), [design 05, données d'intensité carbone](design/05-GREENOPS-AND-CARBON-FR.md#données-dintensité-carbone).
- **Ne soutient pas :** les réseaux infranationaux, une intensité fondée sur la consommation.

### Electricity Maps 2024

- **Référence :** Electricity Maps, données annuelles et horaires d'intensité carbone par zone, fondées sur la consommation. https://portal.electricitymaps.com/datasets
- **Statut :** jeu de données
- **Lecture :** page consultée en 2026-12, par une [copie archivée](https://web.archive.org/web/20251013155038/https://portal.electricitymaps.com/datasets?zone=US) du portail des jeux de données (13 octobre 2025), l'[article du centre d'aide](https://help.electricitymaps.com/en/articles/13169264-datasets-and-csv-downloads) sur ces jeux et la [méthodologie](https://www.electricitymaps.com/data/methodology). L'adresse du portail mène désormais à la carte en direct, et les fichiers sont réservés aux usages académiques et à la comptabilité Scope 2.
- **Parties lues :** la liste des fichiers de la page archivée du portail, l'article du centre d'aide et la partie I de la méthodologie.
- **Non lu :** les fichiers eux-mêmes, qui demandent un compte. Les niveaux embarqués dans Perf Sentinel n'en ont pas été redérivés.
- **Établit :** L'intensité carbone par zone du réseau (article du centre d'aide, sous « What CSV datasets include »), annuelle et horaire (page archivée du portail, sous « Datasets »). Elle est fondée sur la consommation (méthodologie, sous « I. Foundational Methodological Choices »).
- **Utilisée dans Perf Sentinel pour :** les lignes infranationales de `MANUAL_CARBON_ROWS` dans `score/carbon.rs` et les niveaux auxquels certains profils horaires sont recalés (`score/carbon_profiles.rs` : France, Allemagne, Brésil), [LIMITATIONS-FR.md, profils carbone horaires](LIMITATIONS-FR.md#profils-carbone-horaires).

### Electricity Maps API

- **Référence :** API Electricity Maps, intensité carbone en direct par zone, facteur d'émission `lifecycle` ou `direct`. https://app.electricitymaps.com/developer-hub/api/reference
- **Statut :** jeu de données
- **Lecture :** via le client de `score/electricity_maps/`, avec la [documentation de l'API](https://app.electricitymaps.com/docs), ouverte dans un navigateur, vérifié en 2026-12. Le client appelle la version 4 de l'API, et la documentation décrit la version 5.
- **Parties lues :** champs `carbonIntensity`, `isEstimated`, `estimationMethod`, pages facteurs d'émission et migration depuis v4.
- **Non lu :** les autres points d'accès de l'API.
- **Établit :** L'intensité carbone en direct par zone (champ `carbonIntensity`), avec un facteur en cycle de vie ou un facteur direct, qui ne compte que les émissions « released directly from the operation of the power plant (like burning fuel) » (sous « Emission factors »).
- **Utilisée dans Perf Sentinel pour :** la source d'intensité `real_time` quand `[green.electricity_maps]` est configuré, [CONFIGURATION-FR.md](CONFIGURATION-FR.md), [design 05](design/05-GREENOPS-AND-CARBON-FR.md#intégration-intensité-temps-réel-electricity-maps), [METHODOLOGY-FR.md](METHODOLOGY-FR.md#introduction--énergie-et-sci-v10).

### ENTSO-E Transparency Platform

- **Référence :** ENTSO-E Transparency Platform, production par filière en Europe, alimentée par les gestionnaires de réseau de transport (EirGrid, TenneT, Svenska kraftnät, Elia, Fingrid, Terna, REE, PSE, Statnett et d'autres). https://transparency.entsoe.eu/
- **Statut :** jeu de données
- **Lecture :** page consultée en 2026-12, la [description de la production par filière](https://transparencyplatform.zendesk.com/hc/en-us/articles/16648290299284-Actual-Generation-per-Production-Type-16-1-B-C) de la plateforme, ouverte dans un navigateur.
- **Parties lues :** les descriptions de la production publiée au titre des articles 16.1.b et 16.1.c, et leurs notes par zone.
- **Non lu :** les données elles-mêmes. Les formes de profils embarquées dans Perf Sentinel n'en ont pas été redérivées.
- **Établit :** La production nette par filière et par unité de temps du marché, estimée quand elle n'est pas connue (sous « Aggregated generation per type »). Elle couvre des pays, des zones de contrôle et des zones de dépôt des offres (colonne « Area » des notes par zone).
- **Utilisée dans Perf Sentinel pour :** les formes des profils horaires européens, 2022 à 2024 (`score/carbon_profiles.rs`, y compris les crédits par gestionnaire des profils européens sur année plate), [LIMITATIONS-FR.md, profils carbone horaires](LIMITATIONS-FR.md#profils-carbone-horaires), [design 05, profils horaires](design/05-GREENOPS-AND-CARBON-FR.md#profils-horaires-dintensité-carbone).
- **Ne soutient pas :** des formes mesurées sur l'année en cours (les profils sont des moyennes statiques).

### EIA Open Data

- **Référence :** U.S. Energy Information Administration, API Open Data, production horaire par combustible et par balancing authority (PJM, MISO, CAISO, BPA et d'autres). https://www.eia.gov/opendata/
- **Statut :** jeu de données
- **Lecture :** page consultée en 2026-12, le portail Open Data et sa page [About the EIA-930 data](https://www.eia.gov/electricity/930-content/about.html), ouverts dans un navigateur.
- **Parties lues :** les données publiées, leurs descriptions, le pas de temps et la description des fichiers de la page EIA-930.
- **Non lu :** l'API elle-même, qui demande une clé. Les formes de profils embarquées dans Perf Sentinel n'en ont pas été redérivées.
- **Établit :** La production nette horaire par source d'énergie pour chaque balancing authority des 48 États contigus (sous « Downloadable .csv files »), limitée aux unités de production qu'une autorité gère ou voit (sous « Net generation and net generation by energy source »).
- **Utilisée dans Perf Sentinel pour :** les profils horaires américains (`us-east-1`, `us-east-2`, `us-west-1`, `us-west-2` dans `score/carbon_profiles.rs`), [LIMITATIONS-FR.md, profils carbone horaires](LIMITATIONS-FR.md#profils-carbone-horaires).

### AEMO and OpenNEM

- **Référence :** Australian Energy Market Operator, données de production à 5 minutes du National Electricity Market, lues par OpenNEM (devenu Open Electricity). https://openelectricity.org.au/
- **Statut :** jeu de données
- **Lecture :** page consultée en 2026-12, la page de présentation du site et le [guide des réseaux](https://docs.openelectricity.org.au/guides/networks) de sa documentation.
- **Parties lues :** la description du National Electricity Market (guide des réseaux) et le texte de mission (page de présentation).
- **Non lu :** les données elles-mêmes. La forme du profil embarquée dans Perf Sentinel n'en a pas été redérivée.
- **Établit :** Les données de production du National Electricity Market au pas de 5 minutes (guide des réseaux, sous « Primary Networks »).
- **Utilisée dans Perf Sentinel pour :** le profil horaire de Sydney (`ap-southeast-2`) dans `score/carbon_profiles.rs`, [RELEASE-PROCEDURE-FR.md](RELEASE-PROCEDURE-FR.md).

### NESO Carbon Intensity API

- **Référence :** National Energy System Operator (anciennement National Grid ESO), API Carbon Intensity pour la Grande-Bretagne, CC BY 4.0 et conditions de l'API. https://api.carbonintensity.org.uk
- **Statut :** jeu de données
- **Lecture :** via le client du flux `score/grid_feed/neso.rs`, avec la [méthodologie de prévision](https://www.neso.energy/data-portal/national-carbon-intensity-forecast/national_carbon_intensity_forecast_methodology) de NESO (édition de mai 2024), vérifié en 2026-12.
- **Parties lues :** les champs `from`, `intensity.actual` et `intensity.forecast`, et toute la méthodologie (3 pages).
- **Non lu :** les points d'accès régionaux et statistiques de l'API.
- **Établit :** L'intensité CO2 directe de l'électricité consommée en Grande-Bretagne, à la demi-heure, importations comprises, émissions amont laissées de côté (méthodologie, p. 1 et 2). La biomasse compte pour 120 gCO2/kWh (méthodologie, tableau 1, p. 2), une valeur donnée comme 120 ± 120 dans une comptabilité « consumption-based » (méthodologie, note i, p. 3).
- **Utilisée dans Perf Sentinel pour :** la forme du profil horaire du Royaume-Uni (`eu-west-2`) et les lignes `real_time` en direct étiquetées `neso`, [ENERGY-FR.md, sources](ENERGY-FR.md#sources), [CONFIGURATION-FR.md](CONFIGURATION-FR.md), [design 05, profils horaires](design/05-GREENOPS-AND-CARBON-FR.md#profils-horaires-dintensité-carbone).

### Fraunhofer ISE Energy-Charts

- **Référence :** Fraunhofer Institute for Solar Energy Systems ISE, Energy-Charts. https://www.energy-charts.info/
- **Statut :** jeu de données
- **Lecture :** page consultée en 2026-12, la [documentation de l'API](https://api.energy-charts.info/) et le [graphique des émissions de CO2](https://www.energy-charts.info/charts/co2_emissions/chart.htm?l=en&c=DE), ouvert dans un navigateur.
- **Parties lues :** la description du point d'accès de la production publique, et le titre, la source et les valeurs annuelles du graphique.
- **Non lu :** les autres graphiques et points d'accès. La forme du profil embarquée dans Perf Sentinel n'en a pas été redérivée.
- **Établit :** La production nette d'électricité destinée au réseau public, par filière (documentation de l'API, sous « Public Power »), et les émissions annuelles de CO2 de la production d'électricité en Allemagne, d'après l'Umweltbundesamt (sous « Carbon dioxide emissions from electricity generation in Germany »).
- **Utilisée dans Perf Sentinel pour :** la forme du profil horaire de l'Allemagne (`eu-central-1`), [design 05, profils horaires](design/05-GREENOPS-AND-CARBON-FR.md#profils-horaires-dintensité-carbone).

### RTE éCO2mix

- **Référence :** RTE, données nationales temps réel éCO2mix (`eco2mix-national-tr`) sur la plateforme ouverte ODRÉ, Licence Ouverte v2.0. https://odre.opendatasoft.com/
- **Statut :** jeu de données
- **Lecture :** via le client du flux `score/grid_feed/rte.rs`, avec la description du jeu sur ODRÉ et la [page de RTE sur le CO2 par kWh](https://www.rte-france.com/donnees-publications/eco2mix-donnees-temps-reel/emissions-co2-par-kwh-produit-france), vérifié en 2026-12.
- **Parties lues :** les champs `taux_co2` et `date_heure`, la description du jeu, et le texte de méthode de la page de RTE.
- **Non lu :** les autres champs du jeu de données.
- **Établit :** Les émissions directes par kWh de la production électrique française, estimées au pas de 15 minutes (champ `taux_co2`, et description du jeu). Elles viennent de la seule combustion dans les centrales thermiques, importations exclues (page de RTE, sous « Emissions de gaz à effet de serre liées à la production d'électricité en France »).
- **Utilisée dans Perf Sentinel pour :** la forme du profil horaire de la France (`eu-west-3`) et les lignes `real_time` en direct étiquetées `rte_eco2mix`, [ENERGY-FR.md, sources](ENERGY-FR.md#sources), [CONFIGURATION-FR.md](CONFIGURATION-FR.md).

### Fingrid open data

- **Référence :** Fingrid, jeux de données ouverts 265 (consommation) et 266 (production) de la Finlande, CC BY 4.0. https://data.fingrid.fi/
- **Statut :** jeu de données
- **Lecture :** via le client du flux `score/grid_feed/fingrid.rs`, avec les pages des jeux 265 et 266 et la [page de méthode](https://www.fingrid.fi/en/electricity-market-information/real-time-co2-emissions-estimate/) de Fingrid, vérifié en 2026-12.
- **Parties lues :** les champs `startTime` et `value`, les pages des jeux 265 et 266, et le texte et le tableau 2 de la page de méthode.
- **Non lu :** les autres jeux de données, et l'historique des coefficients au tableau 1 de la page de méthode.
- **Établit :** Les facteurs d'émission de la production ou de la consommation électrique finlandaise au pas de 3 minutes (ligne « Data period » des deux pages). Ils sont directs : l'hydraulique, le nucléaire, l'éolien et le solaire comptent comme sans émission, et le cycle de vie des centrales et des infrastructures est laissé de côté (page de méthode, sous « Real-time CO2 emissions estimate »). En consommation, les importations comptent avec des coefficients par pays mis à jour une fois par an (page de méthode, sous « Real-time CO2 emissions estimate »). Sur une année, la consommation va jusqu'à x1,25 la production, en 2021 (94 contre 75 gCO2/kWh), et le facteur de production en temps réel reste à moins de x1,16 de la statistique officielle de 2018 à 2024 (page de méthode, tableau 2).
- **Utilisée dans Perf Sentinel pour :** les lignes `real_time` en direct étiquetées `fingrid`, [ENERGY-FR.md, sources](ENERGY-FR.md#sources), [CONFIGURATION-FR.md](CONFIGURATION-FR.md).

### Energinet Energi Data Service

- **Référence :** Energinet, Energi Data Service, jeu de données `CO2Emis`, Danemark `DK1` et `DK2`, CC BY 4.0. https://api.energidataservice.dk
- **Statut :** jeu de données
- **Lecture :** via le client du flux `score/grid_feed/energinet.rs`, avec la description du jeu et la [déclaration 2023](https://www.energinet.dk/media/tsfjn5hj/24_06569-4-miljodeklaration-2023-arsgennemnsnit.pdf) d'Energinet (en danois), vérifié en 2026-12.
- **Parties lues :** les colonnes `Minutes5UTC`, `PriceArea` et `CO2Emission`, la description du jeu, et la page 4 de la déclaration 2023.
- **Non lu :** le reste de la déclaration, et les autres jeux de données.
- **Établit :** Le CO2 par kWh consommé au Danemark au pas de 5 minutes, importations comprises (description du jeu, sous « CO2 Emission »). Il est direct : les déclarations auxquelles cette description renvoie ne comptent que la combustion, ni le transport du combustible ni la construction et la fin de vie des centrales (déclaration 2023, p. 4).
- **Utilisée dans Perf Sentinel pour :** les lignes `real_time` en direct étiquetées `energinet`, [ENERGY-FR.md, sources](ENERGY-FR.md#sources), [CONFIGURATION-FR.md](CONFIGURATION-FR.md).

### REE e·sios

- **Référence :** Red Eléctrica (REE), e·sios, indicateur 10355, Espagne péninsulaire, sous les mentions légales d'e·sios. https://api.esios.ree.es
- **Statut :** jeu de données
- **Lecture :** via le client du flux `score/grid_feed/esios.rs`, avec la page de l'indicateur sur e·sios, ouverte dans un navigateur, et la [note de REE sur les émissions de CO2](https://api.esios.ree.es/documents/580/download?locale=es) (mars 2021, en espagnol), vérifié en 2026-12.
- **Parties lues :** champs `value`, `datetime_utc`, `geo_id`, l'encadré de l'indicateur, et la note de REE, qui ne le nomme pas.
- **Non lu :** les autres indicateurs.
- **Établit :** Le CO2 de la production espagnole péninsulaire (champ `geo_id`, 8741 pour la péninsule) au pas de 5 minutes (sous « CO2 ASOCIADO GENERACIÓN T.REAL »). La méthode de REE ne compte que les émissions directes (note, annexe I, p. 5), et laisse de côté celles de l'énergie importée (note, annexe I, p. 8).
- **Utilisée dans Perf Sentinel pour :** les lignes `real_time` en direct étiquetées `ree_esios`, [ENERGY-FR.md, sources](ENERGY-FR.md#sources), [CONFIGURATION-FR.md](CONFIGURATION-FR.md).

### Open Electricity

- **Référence :** Open Electricity (The Superpower Institute), API v4, régions australiennes du NEM et WEM, CC BY-NC 4.0. https://openelectricity.org.au/
- **Statut :** jeu de données
- **Lecture :** via le client du flux `score/grid_feed/open_electricity.rs`, avec les guides des [émissions](https://docs.openelectricity.org.au/guides/emissions) et des [réseaux](https://docs.openelectricity.org.au/guides/networks), vérifié en 2026-12.
- **Parties lues :** les mesures `energy` et `emissions` par `region` et `fueltech`, et les guides des émissions et des réseaux.
- **Non lu :** les points d'accès du marché et des centrales.
- **Établit :** Les émissions directes, « Scope 1 », sans cycle de vie ni extraction du combustible (guide des émissions, sous « Scope Limitations »). Elles ne couvrent que la production locale de chaque région, donc sans les importations (guide des émissions, sous « Interconnector Flows »), au pas de 5 minutes dans le NEM et le WEM (guide des réseaux, sous « Primary Networks »). Le solaire en toiture est compris (champ `solar_rooftop`), depuis une source au pas de 30 minutes (guide des réseaux, sous « Secondary Networks »).
- **Utilisée dans Perf Sentinel pour :** les lignes `real_time` en direct étiquetées `open_electricity`, [ENERGY-FR.md, sources](ENERGY-FR.md#sources), [CONFIGURATION-FR.md](CONFIGURATION-FR.md).

### MAVIR

- **Référence :** MAVIR (gestionnaire du réseau de transport hongrois), graphiques des émissions de CO2 des producteurs nationaux et de leur rapport à la production nationale brute (graphique 1000687), sans licence ouverte. https://www.mavir.hu/web/mavir/co2-kibocsatas-reszaranya-a-brutto-hazai-termelesben
- **Statut :** jeu de données
- **Lecture :** quelques sections, les pages du [ratio](https://www.mavir.hu/web/mavir/co2-kibocsatas-reszaranya-a-brutto-hazai-termelesben), des [émissions](https://www.mavir.hu/web/mavir/hazai-termelok-co2-kibocsatas-mennyisege) et du mix de production brut, ouvertes dans un navigateur, et les exports hongrois et anglais du graphique 1000687, vérifié en 2026-12.
- **Parties lues :** les titres, les axes, les légendes et les courbes des trois graphiques pour les 28 et 29 décembre 2026, et les colonnes des exports.
- **Non lu :** le reste du site, et la méthode, qu'aucune de ces pages ne donne.
- **Établit :** Les émissions de gaz à effet de serre rapportées à la production nationale brute, donc sans les importations, et sans le solaire des ménages et des autoconsommateurs (colonne « Measured ratio of greenhouse gas emission in gross domestic production - w/o HSPP and Prosumer PV generation »). Le pas est de 15 minutes (colonne « Date »). Le ratio est étiqueté en t/MW (sous « CO2 kibocsátás részaránya a bruttó hazai termelésben »), et les émissions en t par 15 minutes, « t/15p » (sous « Hazai termelők CO2 kibocsátás mennyisége »). D'après ces étiquettes, les tonnes par MWh valent quatre fois le ratio imprimé, ce que MAVIR n'a pas confirmé (toutes les parties lues). Les émissions divisées par la production en MW redonnent le ratio à 1 % près dans 90 quarts d'heure sur 92, les 28 et 29 décembre 2026 (toutes les parties lues). Les intitulés se lisent comme des émissions aux centrales, mais aucune page ne dit si le chiffre est direct, ni s'il compte la biomasse et la chaleur des cogénérations (toutes les parties lues).
- **Utilisée dans Perf Sentinel pour :** le flux `[green.mavir]`, suspendu depuis la 0.58.4, [CONFIGURATION-FR.md](CONFIGURATION-FR.md), et les lignes étiquetées `mavir` des rapports de la 0.32.0 à la 0.58.3.
- **Ne soutient pas :** une intensité carbone de l'électricité hongroise. Les 28 et 29 décembre 2026, ni le ratio imprimé ni son quadruple ne tombent dans l'intervalle que Perf Sentinel attend du mix de production, et les émissions montent quand la production au gaz baisse.

### em6

- **Référence :** em6 (Energy Market Services, Transpower), intensité carbone courante, Nouvelle-Zélande, tous droits réservés. https://api.em6.co.nz/ords/em6/data_api
- **Statut :** jeu de données
- **Lecture :** via le client du flux `score/grid_feed/em6.rs`, avec la [méthodologie carbone](https://web.archive.org/web/20260208071130/https://www.ems.co.nz/documents/817/em6_carbon_intensity_1.6.pdf) de l'opérateur (version 1.6, novembre 2025, copie archivée le 8 février 2026), vérifié en 2026-12. Le site de l'opérateur répond HTTP 403.
- **Parties lues :** les champs `timestamp` et `nz_carbon_gkwh`, et la méthodologie jusqu'à ses exemples d'API.
- **Non lu :** les exemples d'API de la méthodologie, et les autres flux d'em6.
- **Établit :** Le CO2 de la production d'électricité en Nouvelle-Zélande, avec des facteurs d'émission donnés aux seules unités qui produisent du CO2, donc direct (méthodologie, sous « Methodology »), au pas de 30 minutes (champ `timestamp`). Il couvre la production raccordée au réseau, la production raccordée en aval (« embedded generation ») n'étant pas visible (méthodologie, sous « Limitations »), sans la décharge des batteries (méthodologie, sous « Batteries »).
- **Utilisée dans Perf Sentinel pour :** les lignes `real_time` en direct étiquetées `em6`, [ENERGY-FR.md, sources](ENERGY-FR.md#sources), [CONFIGURATION-FR.md](CONFIGURATION-FR.md).

### Uptime Institute 2024

- **Référence :** Uptime Institute, *Global Data Center Survey 2024*, et Uptime Institute Journal, "Large data centers are mostly more efficient, analysis confirms", 7 février 2024.
- **Statut :** rapport d'industrie
- **Lecture :** quelques sections, PDF paginé de l'enquête et billet sur sa page web, vérifié en 2026-12.
- **Parties lues :** les pages 7 à 9 et la figure 2 de l'enquête, ses autres mentions du PUE, et le billet en entier.
- **Non lu :** le reste de l'enquête.
- **Établit :** L'enquête 2024 donne un PUE moyen du secteur de 1,56 (p. 7), sur le plus grand centre de données de chaque répondant (n = 526, figure 2, p. 8), et ne publie que des moyennes, sans dispersion (toutes les parties lues), hors la remarque que beaucoup de sites récents atteignent 1,3 (p. 8). Le billet donne 1,58 pour 2023, pondéré par répondant, et un chiffre pondéré par la capacité de 1,47, sur les données 2023 (sous « Influence of larger sites on PUE »).
- **Utilisée dans Perf Sentinel pour :** `K_PUE_GENERIC` dans `score/uncertainty.rs`, [SCHEMA-FR.md, bornes de carbone](SCHEMA-FR.md#bornes-de-carbone-v19), [design 05, valeurs PUE](design/05-GREENOPS-AND-CARBON-FR.md#valeurs-pue).
- **Ne soutient pas :** une dispersion autour du PUE moyen.

### Uptime Institute 2025

- **Référence :** D. Donnellan, A. Lawrence, D. Bizo, O. Rogers, P. Judge, J. Davis, M. Smolaks, R. Weinschenk, *Uptime Institute Global Data Center Survey 2025*, UII Keynote Report 180, juillet 2025.
- **Statut :** rapport d'industrie
- **Lecture :** quelques sections, PDF paginé de l'enquête, vérifié en 2026-12.
- **Parties lues :** la section PUE, p. 7 et 8, avec la figure 2.
- **Non lu :** le reste de l'enquête.
- **Établit :** Le PUE annuel des répondants avait une moyenne pondérée de 1,54 en 2025 (p. 7), sur 681 répondants, après 1,58 en 2023 et 1,56 en 2024 (figure 2). C'était la sixième année consécutive où ce chiffre a à peine bougé (p. 7). Parmi les répondants, 15 % déclarent 1,3 ou mieux, et la moyenne est de 1,48 pour les sites d'environ cinq ans au plus et de 1,44 à partir de 20 MW (p. 8).
- **Utilisée dans Perf Sentinel pour :** `GENERIC_PUE` = 1,5 dans `score/carbon.rs`, `K_PUE_GENERIC` dans `score/uncertainty.rs`, [design 05, valeurs PUE](design/05-GREENOPS-AND-CARBON-FR.md#valeurs-pue).

### Google 2026

- **Référence :** Google, "Data center efficiency". https://datacenters.google/efficiency/
- **Statut :** rapport d'industrie
- **Lecture :** texte intégral de la page, vérifié en 2026-12.
- **Établit :** Un PUE de la flotte sur douze mois glissants de 1,09 au quatrième trimestre 2024 (sous « 2024 PUE Yearly Report ») et au deuxième trimestre 2026, avec des campus de 1,04 à 1,15 au deuxième trimestre 2026, parmi ceux qui ont au moins douze mois de données (sous « 2026 PUE Yearly Report »).
- **Utilisée dans Perf Sentinel pour :** le PUE GCP de 1,09 dans `Provider::pue` (`score/carbon.rs`), `K_PUE_PROVIDER` dans `score/uncertainty.rs`, [design 05, valeurs PUE](design/05-GREENOPS-AND-CARBON-FR.md#valeurs-pue).
- **Ne soutient pas :** la dispersion des autres fournisseurs (étendue à eux par analogie).

### AWS 2024

- **Référence :** Amazon, page de durabilité "AWS Cloud". https://sustainability.aboutamazon.com/products-services/aws-cloud
- **Statut :** rapport d'industrie
- **Lecture :** page consultée en 2026-12.
- **Parties lues :** le texte sous « Power usage effectiveness », et les tableaux du PUE par zone et par région AWS, avec leur fichier CSV.
- **Non lu :** le reste de la page, et la méthodologie du PUE à laquelle elle renvoie.
- **Établit :** Un PUE moyen mondial de 1,15 pour 2024 et de 1,14 pour 2025 (sous « Power usage effectiveness », et ligne « Global » du tableau). Par région AWS, il va de 1,07 (Melbourne) à 1,46 (Hyderabad) en 2024, avec 1,35 à Francfort et 1,42 à Mumbai (sous « See available regions PUE and WUE »).
- **Utilisée dans Perf Sentinel pour :** le PUE AWS de 1,15 dans `Provider::pue` (`score/carbon.rs`), [design 05, valeurs PUE](design/05-GREENOPS-AND-CARBON-FR.md#valeurs-pue).

### Microsoft 2025

- **Référence :** Microsoft, "Datacenter efficiency". https://datacenters.microsoft.com/sustainability/efficiency/
- **Statut :** rapport d'industrie
- **Lecture :** texte intégral de la page, ouverte dans un navigateur, vérifié en 2026-12. Le site répond HTTP 403 aux récupérations automatisées.
- **Établit :** Un PUE mondial de 1,17 pour l'exercice FY25 (juillet 2024 à juin 2025) et de 1,16 pour FY24 (ligne « Global »), sur les centres de données que Microsoft possède et contrôle entièrement et qui étaient en service depuis 12 mois au moment du calcul (sous « What is WUE? », dans les notes du tableau). Pour FY25, l'Asie-Pacifique est à 1,28 et les deux autres régions à 1,16 (lignes « Asia Pacific », « Americas » et « Europe, Middle East & Africa »).
- **Utilisée dans Perf Sentinel pour :** le PUE Azure de 1,17 dans `Provider::pue` (`score/carbon.rs`), [design 05, valeurs PUE](design/05-GREENOPS-AND-CARBON-FR.md#valeurs-pue).

### OVHcloud 2025

- **Référence :** OVHcloud, "PUE, WUE, REF values, Fiscal Year 2025". https://www.ovhcloud.com/sites/default/files/external_files/kpis_fy25.pdf
- **Statut :** rapport d'industrie
- **Lecture :** texte intégral, vérifié en 2026-12.
- **Établit :** Un PUE du groupe de 1,24 pour l'exercice 2025 (ligne « OVH Group »), avec des centres de données de 1,19 (Strasbourg, Erith, Limburg) à 1,36 (Vint Hill, colonne « PUE »).
- **Utilisée dans Perf Sentinel pour :** le PUE OVHcloud de 1,24 dans `Provider::pue` (`score/carbon.rs`), [design 05, valeurs PUE](design/05-GREENOPS-AND-CARBON-FR.md#valeurs-pue).

### Scaleway 2025

- **Référence :** Scaleway, *Impact Report 2025*. https://www-uploads.scaleway.com/Impact_Report2025_22ee3a8232.pdf
- **Statut :** rapport d'industrie
- **Lecture :** quelques sections, PDF paginé, vérifié en 2026-12.
- **Parties lues :** les pages 23 à 28, 31 et 32 (indicateurs clés, tableau des centres de données, PUE et WUE, centres français).
- **Non lu :** le reste du rapport.
- **Établit :** Un PUE moyen de 1,375 en 2024 (p. 25) sur dix centres de données, quatre en France, trois aux Pays-Bas, trois en Pologne (p. 23), de 1,24 (WAW2) à 1,50 (WAW1 et WAW3, tableau de la p. 25). Le rapport ne dit pas comment cette moyenne est faite (toutes les parties lues). D'après son tableau, la moyenne simple est de 1,395 et la moyenne pondérée par l'électricité d'environ 1,29 à 1,30, DC5 en prenant 71 % avec un PUE de 1,25 (calculé ici, tableau de la p. 25).
- **Utilisée dans Perf Sentinel pour :** le PUE Scaleway de 1,375 dans `Provider::pue` (`score/carbon.rs`), [design 05, valeurs PUE](design/05-GREENOPS-AND-CARBON-FR.md#valeurs-pue).

<a id="life-cycle-embodied-carbon-and-accounting-frameworks"></a>

## Cycle de vie, carbone embarqué et cadres comptables

*Utilisé pour :* le terme embarqué M, le cadre SCI de la formule carbone, le modèle d'incertitude et la part évitable.

### Boavizta

- **Référence :** Boavizta, documentation de BoaviztAPI (pages "Error margin" et "Consumption profiles") et ticket Boavizta/boaviztapi#214. https://doc.api.boavizta.org/, https://github.com/Boavizta/boaviztapi/issues/214
- **Statut :** documentation d'outil
- **Lecture :** texte intégral des deux pages de documentation et du ticket #214 avec ses commentaires, vérifié en 2026-12.
- **Établit :** Le `min` et le `max` de BoaviztAPI ne couvrent que l'incertitude des entrées incomplètes (sous « Error margin from incomplete user input »), comme la configuration de l'équipement (ticket #214, sous « Problem ») ou un lieu d'usage par défaut (sous « Error margin from default values »). Ils sont calculés à la valeur la plus basse et à la plus haute, par exemple une petite et une grande quantité de RAM (ticket #214, sous « Problem »). « We do not take into account the error margin from the impact factors in the API » (sous « Error margin from the impact factors »), et les marges d'erreur des profils de consommation sont « not yet implemented » (sous « Consumption profile »). Une réponse de GWP embarqué pour un serveur, fin de vie exclue, s'étend de x0,40 à x3,16 autour de sa valeur, soit 252,48 à 2010,6 kgCO2e pour 636,11 (ticket #214, sous « Problem »).
- **Utilisée dans Perf Sentinel pour :** `K_EMBODIED` dans `score/uncertainty.rs`, [SCHEMA-FR.md, bornes de carbone](SCHEMA-FR.md#bornes-de-carbone-v19), [METHODOLOGY-FR.md, bornes de carbone](METHODOLOGY-FR.md#bornes-de-carbone), le terme embarqué, [design 05, carbone embarqué](design/05-GREENOPS-AND-CARBON-FR.md#carbone-embarqué-terme-m).
- **Ne soutient pas :** l'allocation du carbone embarqué par requête (aucune source n'existe, comme le dit le code), un intervalle de confiance statistique.

### Green Software Foundation 2024

- **Référence :** Green Software Foundation, *Software Carbon Intensity (SCI) Specification*, texte en version 1.1.0, https://sci.greensoftware.foundation/. La version 1.0 a été publiée comme ISO/IEC 21031:2024, *Information technology, Software Carbon Intensity (SCI) specification* (ISO/IEC JTC 1, mars 2024).
- **Statut :** norme ou spécification
- **Lecture :** texte intégral de la version 1.1.0 sur le site de la GSF, vérifié en 2026-12.
- **Non lu :** le texte ISO (payant).
- **Établit :** SCI = (O + M) par R (sous « Methodology summary »). Pour l'intensité du réseau des émissions opérationnelles O, quand la consommation d'électricité est raccordée à un réseau, « the short run marginal, long run marginal, or average emissions grid intensity of that grid shall be used, which excludes any market-based measures » (sous « Region-specific carbon intensity »). La part des émissions embarquées d'une application logicielle vaut M = TE x TS x RS (sous « Embodied emissions »). Des données modélisées sont admises quand les données réelles manquent (« the SCI allows for data generated through modeling, using best estimates instead », sous « Introduction »).
- **Utilisée dans Perf Sentinel pour :** le cadre SCI `carbon = E x I + M`, appliqué sous la forme `E x PUE x I + M`, l'allocation du carbone embarqué, [METHODOLOGY-FR.md](METHODOLOGY-FR.md#introduction--énergie-et-sci-v10), [ENERGY-FR.md, d'où vient chaque chiffre](ENERGY-FR.md#doù-vient-chaque-chiffre), [ENERGY-FR.md, ce que les chiffres ne sont pas](ENERGY-FR.md#ce-que-les-chiffres-ne-sont-pas), [LIMITATIONS-FR.md, sémantique SCI](LIMITATIONS-FR.md#sémantique-sci-v10--numérateur-vs-intensité), [design 05](design/05-GREENOPS-AND-CARBON-FR.md#alignement-sci-v10).
- **Ne soutient pas :** un coefficient, un modèle d'incertitude ou des bornes.

### GHG Protocol 2011

- **Référence :** GHG Protocol, *Quantitative Inventory Uncertainty*, guide associé au Product Standard et au Corporate Value Chain (Scope 3) Standard, PDF non daté (fichier créé en octobre 2011). https://ghgprotocol.org/sites/default/files/Quantitative%20Uncertainty%20Guidance.pdf
- **Statut :** norme ou spécification
- **Lecture :** texte intégral, les deux équations et les figures lues sur les images des pages, vérifié en 2026-12.
- **Établit :** Pour les données d'activité et les facteurs d'émission, la loi log-normale « is often determined to be a reasonable fit » (p. 1). L'intervalle géométrique à 95 % approché va de moyenne / GSD² à moyenne x GSD² (note 21, p. 10). Les facteurs d'incertitude d'une même entrée donnent son GSD² par exp(√Σ(ln U)²), facteur de base compris (p. 2), et ceux de la matrice de pedigree « are ultimately based on expert judgment » (p. 1). Des entrées log-normales indépendantes se propagent à un total en sommant le carré de leur ln GSD, chacun pondéré par le carré de sa sensibilité (p. 3). Son tableau 2 suggère des facteurs d'incertitude de base par catégorie, 3,00 pour l'infrastructure (tableau 2, p. 3), un minimum qui « may vary by process type or other factors » (p. 2).
- **Utilisée dans Perf Sentinel pour :** le modèle `ghg_lognormal_bounds_v3` et `K_EMBODIED` dans `score/uncertainty.rs`, [METHODOLOGY-FR.md, bornes de carbone](METHODOLOGY-FR.md#bornes-de-carbone), [LIMITATIONS-FR.md, incertitude](LIMITATIONS-FR.md#incertitude--bornes-dérivées-terme-à-terme), [REPORTING-FR.md](REPORTING-FR.md).
- **Ne soutient pas :** les facteurs des autres termes, l'allocation du carbone embarqué par requête, un facteur dont les deux côtés diffèrent, la somme des bornes entre termes (deux règles propres à Perf Sentinel, la seconde prudente).

### GHG Protocol 2015

- **Référence :** M. Sotos (WRI), *GHG Protocol Scope 2 Guidance: An amendment to the GHG Protocol Corporate Standard*, WRI et WBCSD, 2015. https://ghgprotocol.org/scope-2-guidance
- **Statut :** norme ou spécification
- **Lecture :** quelques sections, PDF du site du GHG Protocol avec ses corrections jusqu'à avril 2025, vérifié en 2026-12.
- **Parties lues :** section 5.3 du chapitre 5 (périmètre du scope 2), section 6.5 et tableau 6.2 du chapitre 6 (facteurs location-based).
- **Non lu :** les autres sections et chapitres, et les annexes.
- **Établit :** Le scope 2 ne comprend que les émissions indirectes de la production, celles des combustibles en amont, du transport et de la distribution relevant du scope 3, catégorie 3 (section 5.3, p. 34), et les facteurs d'émission location-based « should convey combustion-only (direct) GHG emission rates » (tableau 6.2, p. 47).
- **Utilisée dans Perf Sentinel pour :** le commentaire sur `EmissionFactorType::Direct` dans `score/electricity_maps/config.rs`.

### Published request rates 2010-2026

- **Référence :** Chiffres publics de 28 opérateurs sur leur trafic de production et leur nombre de serveurs, 2010 à 2026 : blogs techniques, études de cas de High Scalability, pages de déploiement d'éditeurs, un rapport annuel, un article de conférence (doi:10.1109/iiswc.2010.5649408) et un tableau de bord public de métriques. Chaque opérateur et son lien : [design 05, débit de requêtes derrière le défaut](design/05-GREENOPS-AND-CARBON-FR.md#débit-de-requêtes-derrière-le-défaut).
- **Statut :** rapport d'industrie
- **Lecture :** quelques sections, les sources listées dans [le tableau du design 05](design/05-GREENOPS-AND-CARBON-FR.md#débit-de-requêtes-derrière-le-défaut), vérifié en 2026-12. Le rapport annuel de Travelport a été lu par un outil de résumé.
- **Parties lues :** pour chacun des 28 opérateurs, le trafic et le nombre de serveurs.
- **Non lu :** le reste de chaque source.
- **Établit :** Le débit moyen par serveur physique, une fois converti, va de 0,81 à 85 requêtes par seconde chez les 28 opérateurs, avec une moyenne géométrique de 7,3 (calculé à partir de [le tableau du design 05](design/05-GREENOPS-AND-CARBON-FR.md#débit-de-requêtes-derrière-le-défaut)).
- **Utilisée dans Perf Sentinel pour :** `K_EMBODIED_DEFAULT_RATE` dans `score/uncertainty.rs`, les bornes de la valeur embarquée par défaut, [LIMITATIONS-FR.md, incertitude](LIMITATIONS-FR.md#incertitude--bornes-dérivées-terme-à-terme).
- **Ne soutient pas :** un intervalle à 95 % mesuré (un échantillon de commodité d'opérateurs qui publient, leurs chiffres non audités), un débit pour des applications internes peu utilisées.

### UNEP/SETAC 2011

- **Référence :** UNEP/SETAC Life Cycle Initiative, *Global Guidance Principles for Life Cycle Assessment Databases: A Basis for Greener Processes and Products* (« Shonan Guidance Principles »), dir. G. Sonnemann et B. Vigon, UNEP, Paris, 2011.
- **Statut :** guide institutionnel
- **Lecture :** quelques sections, le [PDF hébergé par le dépôt de l'IBICT](https://bdlis.ibict.br/bitstreams/0528d402-83f5-4770-b160-32c0db3d58d0/download), vérifié en 2026-12.
- **Parties lues :** les définitions du glossaire des approches attributionnelle et conséquentielle, p. 132 et 133.
- **Non lu :** le reste du guide.
- **Établit :** Les définitions du glossaire de l'approche attributionnelle (p. 132) et de l'approche conséquentielle (p. 133).
- **Utilisée dans Perf Sentinel pour :** [METHODOLOGY-FR.md, l'énergie évitable est une part attributionnelle](METHODOLOGY-FR.md#lénergie-évitable-est-une-part-attributionnelle), [ENERGY-FR.md, ce que les chiffres ne sont pas](ENERGY-FR.md#ce-que-les-chiffres-ne-sont-pas), [LIMITATIONS-FR.md](LIMITATIONS-FR.md#lévitable-est-une-part-attributionnelle-pas-une-économie).
- **Ne soutient pas :** un chiffre de ce que fait gagner une correction.

### WBCSD 2023

- **Référence :** World Business Council for Sustainable Development, *Guidance on Avoided Emissions*, mars 2023.
- **Statut :** guide institutionnel
- **Lecture :** quelques sections, la [copie d'Internet Archive du 23 mars 2023](https://web.archive.org/web/20230323180039/https://www.wbcsd.org/contentwbc/download/15909/229494/1), vérifié en 2026-12. Le site d'archive du WBCSD n'a pas répondu.
- **Parties lues :** la définition des émissions évitées (p. 14 et 17) et les principes de déclaration (p. 10 et section 6.1.1, p. 40).
- **Non lu :** le reste du guide, et sa version 2.0 de juillet 2025 (téléchargement derrière un formulaire d'inscription).
- **Établit :** Les émissions évitées sont « the result of a comparative assessment between a scenario including the use of a given solution, and a hypothetical scenario where the solution is not present » (p. 14), et elles « shall always be reported separately from » les inventaires d'émissions (p. 10, et section 6.1.1, p. 40).
- **Utilisée dans Perf Sentinel pour :** garder les chiffres évitables à côté des totaux, jamais soustraits, [METHODOLOGY-FR.md, l'énergie évitable est une part attributionnelle](METHODOLOGY-FR.md#lénergie-évitable-est-une-part-attributionnelle), [ENERGY-FR.md, ce que les chiffres ne sont pas](ENERGY-FR.md#ce-que-les-chiffres-ne-sont-pas).
- **Ne soutient pas :** une exigence directe sur Perf Sentinel (le guide vise les déclarations d'entreprise et ne vaut ici que par analogie).

<a id="database-and-software-energy"></a>

## Énergie des bases de données et du logiciel

*Utilisé pour :* la prémisse et les réserves des coefficients par opération, et le classement par chiffres relatifs.

### Tsirogiannis et al. 2010

- **Référence :** D. Tsirogiannis, S. Harizopoulos, M. A. Shah, "Analyzing the energy efficiency of a database server", ACM SIGMOD 2010, p. 231-242. doi:10.1145/1807167.1807194
- **Statut :** conférence à comité de lecture
- **Lecture :** texte intégral, la [copie hébergée par l'université d'Anvers](https://adrem.uantwerpen.be/sites/default/files/energy_sigmod10.pdf), vérifié en 2026-12.
- **Établit :** Sur un serveur de 2009 à 8 cœurs (sections 2 et 3) exécutant des charges analytiques (section 1.3), la puissance CPU de différents opérateurs de base de données à utilisation CPU égale peut varier jusqu'à 60 % (résumé), et la puissance au repos du serveur entier représente environ la moitié de sa puissance de pointe (section 1.1). Sur ce serveur, en comptant la puissance du système entier (section 3), la configuration la plus performante est aussi la plus efficace en énergie dans presque tous les cas, et les exceptions gagnent moins de 10 % d'efficacité énergétique (section 1).
- **Utilisée dans Perf Sentinel pour :** l'idée que les familles d'opérations n'ont pas le même coût et la réserve sur les ratios par comptage, [ENERGY-FR.md, ce que les chiffres ne sont pas](ENERGY-FR.md#ce-que-les-chiffres-ne-sont-pas), [LIMITATIONS-FR.md, coefficients énergétiques par opération](LIMITATIONS-FR.md#coefficients-énergétiques-par-opération), [design 05, coefficients énergétiques par opération](design/05-GREENOPS-AND-CARBON-FR.md#coefficients-énergétiques-par-opération).
- **Ne soutient pas :** les poids par verbe SQL (l'article n'exécute que des requêtes de lecture et ne compare aucun verbe SQL), un chiffre d'énergie par requête, une conclusion sur les charges OLTP (les auteurs disent que leurs résultats ne s'y appliquent pas directement).

### Xu et al. 2010

- **Référence :** Z. Xu, Y.-C. Tu, X. Wang, "Exploring power-performance tradeoffs in database systems", IEEE ICDE 2010, p. 485-496. doi:10.1109/ICDE.2010.5447840
- **Statut :** conférence à comité de lecture
- **Lecture :** texte intégral de la [copie d'auteur à l'université de Floride du Sud](https://cse.usf.edu/~tuy/pub/ICDE10.pdf), un fichier de juin 2009, vérifié en 2026-12.
- **Non lu :** la version publiée par l'IEEE.
- **Établit :** L'article teste la puissance qu'un serveur de base de données relationnelle peut économiser quand l'optimiseur de requêtes tient compte du coût en puissance des plans, en arbitrant entre puissance et performance (résumé). Il ne compte que la puissance active, sans celle du serveur au repos (section V). Sa fonction de coût met en balance la puissance et le temps estimés d'un plan, et ne vaut son énergie que pour un réglage, n = 1 (section IV.B, équation 1).
- **Utilisée dans Perf Sentinel pour :** [LIMITATIONS-FR.md, coefficients énergétiques par opération](LIMITATIONS-FR.md#coefficients-énergétiques-par-opération), [design 05, coefficients énergétiques par opération](design/05-GREENOPS-AND-CARBON-FR.md#coefficients-énergétiques-par-opération).
- **Ne soutient pas :** un coût par verbe SQL, ou une énergie par opération (ses coûts par ligne, par page et par type de parcours sont des puissances, sur un serveur, tableaux III et VI).

### Lella et al. 2024

- **Référence :** H. S. Lella, R. Chattaraj, S. Chimalakonda, M. Kurra, "Towards Comprehending Energy Consumption of Database Management Systems - A Tool and Empirical Study", EASE 2024, p. 272-281. doi:10.1145/3661167.3661174 (prépublication arXiv:2311.08961, « DBJoules »).
- **Statut :** conférence à comité de lecture
- **Lecture :** texte intégral de la prépublication (v1 arXiv), vérifié en 2026-12.
- **Non lu :** la version EASE.
- **Établit :** Dans la prépublication, DBJoules estime l'énergie CPU comme TDP x utilisation CPU x durée, l'utilisation étant lue avec psutil (section III, équation 1), plus une énergie de la RAM à 0,375 W par Go de mémoire allouée (section III, équation 2), et ne prend en charge que Windows (section V). Sur MySQL et PostgreSQL, ses estimations moyennes pour un SELECT, un INSERT, un UPDATE et un DELETE tiennent dans un facteur 1,42, dans un ordre qui change selon la base, le jeu de données et la machine (tableau I, nos rapports).
- **Utilisée dans Perf Sentinel pour :** [design 05, coefficients énergétiques par opération](design/05-GREENOPS-AND-CARBON-FR.md#coefficients-énergétiques-par-opération).
- **Ne soutient pas :** un coût mesuré par verbe SQL.

### Sehgal et al. 2010

- **Référence :** P. Sehgal, V. Tarasov, E. Zadok, "Evaluating Performance and Energy in File System Server Workloads", USENIX FAST 2010, p. 253-266. https://static.usenix.org/events/fast10/tech/full_papers/sehgal.pdf
- **Statut :** conférence à comité de lecture
- **Lecture :** texte intégral, vérifié en 2026-12.
- **Établit :** Sur la charge Filebench Web, Ext2 plafonnait à 8 160 opérations par seconde pour 239 W en moyenne, tandis que XFS atteignait 70 992 opérations par seconde « with only 29% more power consumption » (section 5.1). La puissance est celle du système entier, disque compris (section 4), lue sur des wattmètres WattsUP intercalés sur l'alimentation (section 3.1). Les essais d'Ext2 sont dispersés, avec un écart-type « as high as 80% » après 30 exécutions, et en lecture seule, sans les ajouts au fichier de log de cette charge, XFS est 11 % derrière Ext2 (section 5.2). Le classement change avec la charge : avec les options par défaut, XFS arrive dernier sur les charges de serveur de fichiers (section 5.3) et de messagerie (section 5.4), et sur la charge de base de données les quatre systèmes de fichiers sont à égalité sauf Ext2, environ 20 % derrière XFS (section 5.5). Inversées, les barres d'efficacité donnent de 4,4 à 31 mJ par opération sur la charge Web, de 0,17 à 0,73 J sur la messagerie, de 0,54 à 1,1 J sur le serveur de fichiers et de 1,6 à 1,9 J sur la base de données, avec les options par défaut et le repos compris (notre calcul, figures 3b, 5b, 4b et 6b), mais les opérations par seconde sont « not comparable across workloads » (section 5.1).
- **Utilisée dans Perf Sentinel pour :** l'argument selon lequel l'énergie par opération est dominée par la puissance fixe et la pile logicielle, [design 05, coefficients énergétiques par opération](design/05-GREENOPS-AND-CARBON-FR.md#coefficients-énergétiques-par-opération), [LIMITATIONS-FR.md, incertitude](LIMITATIONS-FR.md#incertitude--bornes-dérivées-terme-à-terme).
- **Ne soutient pas :** un coefficient d'énergie par opération.

### Kp et al. 2026

- **Référence :** G. Kp, G. Pierre, R. Rouvoy, "Energy-Efficient Right-Sizing of Kafka-like Message Brokers for IoT Workloads", ACM/SPEC ICPE 2026, p. 208-217. doi:10.1145/3777884.3797015
- **Statut :** conférence à comité de lecture
- **Lecture :** texte intégral de la copie des auteurs sur HAL ([hal-05512966](https://inria.hal.science/hal-05512966v1), CC BY 4.0), pages non numérotées, ouverte dans un navigateur, vérifié en 2026-12.
- **Non lu :** la version de l'ACM, dont la rédaction peut différer.
- **Établit :** Sur des serveurs physiques de trois générations (HDD, SSD SATA, NVMe), la technologie de stockage est « the most critical factor determining broker throughput » (section 1). Sur trois brokers NVMe, la puissance de Kafka monte avec la charge jusqu'à environ 20 % de son débit maximal puis reste assez stable, tandis que celle de Redpanda monte jusqu'à environ 50 % avant de se stabiliser (section 3.8, figure 9). La puissance vient de RAPL par Scaphandre, package CPU et DRAM seulement, et les auteurs s'en servent pour des « comparative trends across configurations, not absolute data center power » (section 3.1). Ils modélisent la puissance d'un cluster par son nombre de nœuds multiplié par la puissance d'un nœud à pleine charge (section 4.5). Ils donnent une seule vérification de ce modèle, 369,6 W prédits contre 399,4 W mesurés sur six nœuds Kafka à SSD SAS (sections 5 et 5.2). L'article ne donne aucune énergie par message (texte entier).
- **Utilisée dans Perf Sentinel pour :** la raison pour laquelle le coefficient de la messagerie n'affirme rien, [design 05, coefficients énergétiques par opération](design/05-GREENOPS-AND-CARBON-FR.md#coefficients-énergétiques-par-opération).
- **Ne soutient pas :** un coefficient d'énergie par publication, la puissance d'un nœud entier ou de ses disques.

### Ruch 2025

- **Référence :** J. Ruch, *Towards Greener Software: Measuring Performance and Energy Efficiency of Enterprise Applications*, projet de master MSE, OST Eastern Switzerland University of Applied Sciences, 2025, encadré par O. Zimmermann.
- **Statut :** mémoire ou thèse
- **Lecture :** quelques sections, le [PDF du mémoire dans le dépôt de l'OST](https://orix.ost.ch/bitstreams/91a83306-b70f-48d8-b77d-057eb3257b08/download), vérifié en 2026-12.
- **Parties lues :** le résumé, les chapitres 1, 5 et 6, et le texte du chapitre 4 (résultats des mesures).
- **Non lu :** les chapitres 2 et 3 (contexte, conception des mesures), les figures et tableaux du chapitre 4, les annexes.
- **Établit :** La performance et la consommation des deux applications Java et Spring Boot mesurées dépendent fortement de facteurs comme le matériel, le système d'exploitation et les détails d'implémentation, tandis que « the relative distribution of energy consumption is comparable across different test environments and enterprise applications » (résumé, p. 3). L'écart entre les deux applications change pourtant avec la machine : le contrôleur de l'une consomme environ 15 fois l'énergie de celui de l'autre sous Windows, et environ 6,5 fois sous Linux (section 4.3.2, p. 80).
- **Utilisée dans Perf Sentinel pour :** classer par chiffres relatifs plutôt que par puissance absolue, [METHODOLOGY-FR.md, ancrage dans la littérature](METHODOLOGY-FR.md#ancrage-dans-la-littérature).
- **Ne soutient pas :** une généralisation au-delà des applications mesurées.

<a id="statistics-correlation-rates-and-proportions"></a>

## Statistiques : corrélation, taux et proportions

*Utilisé pour :* le corrélateur cross-trace, les statistiques du Hub et la précision des détecteurs dans le Hub.

### Benjamini, Yekutieli 2001

- **Référence :** Y. Benjamini, D. Yekutieli, "The control of the false discovery rate in multiple testing under dependency", The Annals of Statistics 29(4), p. 1165-1188, 2001. doi:10.1214/aos/1013699998
- **Statut :** revue à comité de lecture
- **Lecture :** quelques sections, la copie des auteurs de l'article publié, vérifié en 2026-12.
- **Parties lues :** le résumé, et les sections 1, 2 et 5.
- **Non lu :** les sections 3 et 4 (applications, preuve du théorème 1.2) et l'annexe.
- **Établit :** Quand les statistiques de test sont positivement dépendantes par régression sur le sous-ensemble des hypothèses nulles vraies (PRDS, section 1.3, p. 1168), la procédure ascendante (« step-up ») de Benjamini-Hochberg contrôle le taux de fausses découvertes à (m0/m)·q au plus (théorème 1.2, p. 1168), statistiques discrètes comprises (résumé, p. 1165). Appliquée avec q divisé par la somme des 1/i pour i de 1 à m, elle le contrôle sous toute dépendance (théorème 1.3, p. 1169, et section 5, p. 1182).
- **Utilisée dans Perf Sentinel pour :** `fdr_method = "bh"` et `"by"` du corrélateur cross-trace, `stats::q_values` dans `detect/correlate_cross/stats.rs`, [04-DETECTION-FR.md, test de significativité et publication](design/04-DETECTION-FR.md#test-de-significativité-et-publication), [LIMITATIONS-FR.md, corrélation cross-trace](LIMITATIONS-FR.md#corrélation-cross-trace).
- **Ne soutient pas :** une preuve que les comptes de coïncidences du corrélateur sont PRDS (deux paires qui partagent une source partagent son compte), ni un taux de fausses découvertes d'un instantané à l'autre.

### Brown, Cai, DasGupta 2001

- **Référence :** L. D. Brown, T. T. Cai, A. DasGupta, "Interval Estimation for a Binomial Proportion", Statistical Science 16(2), p. 101-133, 2001. doi:10.1214/ss/1009213286
- **Statut :** revue à comité de lecture
- **Lecture :** quelques sections, le PDF publié, dans une copie d'auteur archivée, vérifié en 2026-12.
- **Parties lues :** le résumé (p. 101) et la section 5, « Concluding Remarks » (p. 115).
- **Non lu :** les sections 1 à 4, l'annexe, les commentaires et la réponse des auteurs.
- **Établit :** Pour une proportion binomiale, les auteurs recommandent l'intervalle de Wilson ou l'intervalle de Jeffreys à queues égales quand n ≤ 40, l'intervalle d'Agresti-Coull quand n ≥ 40, et ils déconseillent l'intervalle de Wald standard, dont ils jugent les performances mauvaises (section 5, p. 115).
- **Utilisée dans Perf Sentinel pour :** l'intervalle autour de la précision observée des détecteurs dans le Hub, `Wilson.Interval` dans [`Recaps/Wilson.cs`](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/PerfSentinelHub/Recaps/Wilson.cs) du Hub, [LIMITATIONS-FR.md, ce qu'affirme la précision des détecteurs](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/docs/FR/LIMITATIONS-FR.md#ce-quaffirme-la-précision-des-détecteurs), [ACKNOWLEDGMENTS-FR.md, types d'acquittement](ACKNOWLEDGMENTS-FR.md#types-dacquittement).
- **Ne soutient pas :** un intervalle pour les findings que personne n'a acquittés : l'intervalle traite les acquittements comptés comme des épreuves binomiales, ce que n'est pas un ensemble d'acquittements volontaires et autosélectionnés.

### Donges et al. 2016

- **Référence :** J. F. Donges, C.-F. Schleussner, J. F. Siegmund, R. V. Donner, "Event coincidence analysis for quantifying statistical interrelationships between event time series: On the role of flood events as triggers of epidemic outbreaks", The European Physical Journal Special Topics 225(3), p. 471-487, 2016. doi:10.1140/epjst/e2015-50233-y (prépublication arXiv:1508.03534v2).
- **Statut :** revue à comité de lecture
- **Lecture :** texte intégral de la v2 arXiv, vérifié en 2026-12.
- **Non lu :** la version de la revue.
- **Établit :** Le taux de déclenchement, la part des événements B suivis d'au moins un événement A dans ΔT (éq. 4, p. 4), et, quand les deux séries sont indépendantes et réparties uniformément sur la fenêtre (section 2.3.1, p. 6), une queue binomiale supérieure pour le nombre d'événements en coïncidence (éq. 18 et 21 dans le sens du déclenchement, p. 8). Le test analytique suppose de nombreux événements (éq. 7, p. 6) et des événements B typiquement bien plus espacés que ΔT (éq. 17, p. 8), et l'article désigne une saisonnalité commune comme cause possible de coïncidences significatives entre événements sans lien causal (section 3, p. 15).
- **Utilisée dans Perf Sentinel pour :** le taux de déclenchement `confidence` et le test de coïncidence `stats::eca_test` du corrélateur cross-trace dans `detect/correlate_cross/stats.rs`, [04-DETECTION-FR.md, test de significativité et publication](design/04-DETECTION-FR.md#test-de-significativité-et-publication), [LIMITATIONS-FR.md, corrélation cross-trace](LIMITATIONS-FR.md#corrélation-cross-trace).
- **Ne soutient pas :** une hypothèse nulle en forme close pour des flux en rafales ou pour un pic de trafic commun à la source et à la cible (l'article renvoie les événements groupés aux simulations de Monte-Carlo et aux tests par substituts), ni la forme par strate et son terme de bord, qui sont propres à Perf Sentinel, ni la queue binomiale quand l'éq. 17 n'est pas remplie, qui repose sur un argument propre à Perf Sentinel.

### Fay 2010

- **Référence :** M. P. Fay, "Two-sided Exact Tests and Matching Confidence Intervals for Discrete Data", The R Journal 2(1), p. 53-58, 2010. doi:10.32614/RJ-2010-008
- **Statut :** revue à comité de lecture
- **Lecture :** texte intégral de l'article sur le site du R Journal, vérifié en 2026-12.
- **Établit :** Trois p-values bilatérales pour une statistique discrète, centrale (deux fois la plus petite queue, plafonnée à 1), minlike et blaker, chacune avec son intervalle de confiance assorti (sous « Overview of two-sided exact tests », p. 53-54). La p-value centrale s'accorde avec l'intervalle de Clopper-Pearson (sous « Binomial: one-sample », p. 54), si bien que le test et l'intervalle ne se contredisent jamais (sous « Overview of two-sided exact tests », p. 54). `poisson.test` de R (stats 2.11.0, p. 53) associe une p-value minlike à un intervalle central et peut se contredire : pour 2 événements sur 17 877 contre 10 sur 20 000, la p-value vaut 0,042 et l'intervalle à 95 % va de 0,024 à 1,050 (sous « Poisson: two-sample », p. 55). Sachant leur total, deux comptes de Poisson se ramènent à une binomiale avec θ = m1ρ/(m0 + m1ρ), et la relation inverse transpose l'intervalle binomial en intervalle sur le rapport de taux (sous « Poisson: two-sample », équation 1, p. 55).
- **Utilisée dans Perf Sentinel pour :** la p-value centrale et l'intervalle assorti de `RateRatio.Compare` dans [`Recaps/RateRatio.cs`](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/PerfSentinelHub/Recaps/RateRatio.cs) du Hub, [API-FR.md, Recap](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/docs/FR/API-FR.md#recap), [LIMITATIONS-FR.md, ce qu'affirme une tendance](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/docs/FR/LIMITATIONS-FR.md#ce-quaffirme-une-tendance).
- **Ne soutient pas :** l'accord entre la p-value et l'intervalle une fois que le Hub élargit l'intervalle par `√φ` : l'accord ne vaut que pour l'intervalle exact, si bien qu'une p-value sous 0,05 peut côtoyer une tendance `flat`.

### Gu et al. 2008

- **Référence :** K. Gu, H. K. T. Ng, M. L. Tang, W. R. Schucany, "Testing the Ratio of Two Poisson Rates", Biometrical Journal 50(2), p. 283-298, 2008. doi:10.1002/bimj.200710403
- **Statut :** revue à comité de lecture
- **Lecture :** texte intégral du rapport technique TR356 de la SMU, par sa copie de la Wayback Machine, vérifié en 2026-12.
- **Non lu :** la version de la revue, dont la formulation et la numérotation peuvent différer.
- **Établit :** Une comparaison par simulation de Monte-Carlo, à α 0,05 et pour des taux d'événements γ1 de 1 à 60 (section 4, p. 10), de tests unilatéraux d'un rapport de taux : tests asymptotiques, tests sur des p-values approchées, test conditionnel exact avec et sans mid-p, et test du rapport de vraisemblance (section 2, p. 4-7). Le test conditionnel exact est conservateur pour tous les rapports étudiés, et les niveaux de signification simulés suivent un autre profil quand γ1 est sous 10 environ (section 5.1, p. 11). Le rapport juge le test W5 à stabilisation de variance le plus fiable des tests asymptotiques (section 7, p. 19), et le recommande quand ρ, le rapport testé divisé par t1/t0, dépasse 1 (section 5.2, p. 14).
- **Utilisée dans Perf Sentinel pour :** le caractère conservateur du test exact du Hub, [LIMITATIONS-FR.md, ce qu'affirme une tendance](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/docs/FR/LIMITATIONS-FR.md#ce-quaffirme-une-tendance).
- **Ne soutient pas :** un compte minimal sous lequel le test ne devrait pas tourner : le rapport n'en donne aucun, et le plancher du Hub se déduit du test lui-même.

### Hämäläinen, Webb 2019

- **Référence :** W. Hämäläinen, G. I. Webb, "A tutorial on statistically sound pattern discovery", Data Mining and Knowledge Discovery 33(2), p. 325-377, 2019. doi:10.1007/s10618-018-0590-x (prépublication arXiv:1709.03904v4).
- **Statut :** revue à comité de lecture
- **Lecture :** quelques sections, v4 arXiv, vérifié en 2026-12.
- **Parties lues :** les sections 2.2.1 (lift), 6.1 et 6.2 (tests multiples) avec le tableau 4, et la p. 3 sur le support minimal.
- **Non lu :** les autres sections, et la version de la revue.
- **Établit :** Le lift, P(A, B) / (P(A) P(B)), vaut 1 sous l'indépendance (section 2.2.1, éq. 3, p. 6), et le tutoriel rapporte des règles trouvées par support et confiance minimaux, sur un jeu de données de référence, qui sont en fait des dépendances négatives (section 1, p. 3). Benjamini-Hochberg demande l'indépendance ou certaines formes de dépendance positive, Benjamini-Yekutieli n'en demande aucune (tableau 4, p. 41), au prix de la puissance (section 6.2, p. 41).
- **Utilisée dans Perf Sentinel pour :** le `lift` du corrélateur cross-trace, [04-DETECTION-FR.md, test de significativité et publication](design/04-DETECTION-FR.md#test-de-significativité-et-publication).
- **Ne soutient pas :** le lift du corrélateur comme rapport d'un tableau de contingence : c'est son analogue pour les coïncidences, les co-occurrences observées sur le compte attendu par hasard.

### Wilson 1927

- **Référence :** E. B. Wilson, "Probable Inference, the Law of Succession, and Statistical Inference", Journal of the American Statistical Association 22(158), p. 209-212, 1927. doi:10.1080/01621459.1927.10502953
- **Statut :** revue à comité de lecture
- **Lecture :** texte intégral, le scan JSTOR des p. 209-212, dans le domaine public aux États-Unis depuis 2023, hébergé sur statisticshowto.com, vérifié en 2026-12. Le texte paraît sous la rubrique « NOTES » de la revue, et il n'a pas pu être établi que JASA l'ait fait relire en 1927.
- **Non lu :** la version de Taylor & Francis.
- **Établit :** Résoudre (p0 − p)² = λ²pq/n pour le taux réel p (p. 209) donne un intervalle centré en (p0 + t/2)/(1 + t), avec t = λ²/n, tiré vers 1/2 (p. 210). Wilson appelle « the proper form of probable inference » l'énoncé bâti sur cet intervalle (p. 210), face à l'énoncé usuel bâti sur p0 ± λσ0 (p. 209). Sans aucun succès, la formule de l'intervalle donne la borne supérieure λ²/(n + λ²) (p. 211). La phrase qui traite ce cas imprime cette borne avec un facteur n de trop, que la formule contredit (p. 211).
- **Utilisée dans Perf Sentinel pour :** l'intervalle de score de Wilson autour de la précision observée des détecteurs dans le Hub, `Wilson.Interval` dans [`Recaps/Wilson.cs`](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/PerfSentinelHub/Recaps/Wilson.cs) du Hub, [LIMITATIONS-FR.md, ce qu'affirme la précision des détecteurs](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/docs/FR/LIMITATIONS-FR.md#ce-quaffirme-la-précision-des-détecteurs), [ACKNOWLEDGMENTS-FR.md, types d'acquittement](ACKNOWLEDGMENTS-FR.md#types-dacquittement).
- **Ne soutient pas :** une propriété de couverture de l'intervalle : la note n'en calcule aucune. Ni des épreuves binomiales pour des données surdispersées : Wilson élargit λ quand la dispersion est supernormale (p. 212).

### Przyborowski, Wilenski 1940

- **Référence :** J. Przyborowski, H. Wilenski, "Homogeneity of results in testing samples from Poisson series: with an application to testing clover seed for dodder", Biometrika 31(3-4), p. 313-323, 1940. doi:10.1093/biomet/31.3-4.313
- **Statut :** revue à comité de lecture
- **Lecture :** via Krishnamoorthy et Thomson 2004 (copie d'auteur de l'article publié), [Gu et al. 2008](#gu-et-al-2008) et [Fay 2010](#fay-2010), qui décrivent le test, vérifié en 2026-12. Le titre, le volume, le numéro et les pages ont été vérifiés sur Crossref, qui date l'article de 1940 là où Gu et al. écrivent 1939.
- **Parties lues :** Krishnamoorthy et Thomson 2004 (p. 23-25), Gu et al. 2008 (p. 2 et 7) et Fay 2010 (p. 55), là où ils décrivent le test.
- **Non lu :** l'article lui-même, qui n'est pas en accès libre.
- **Établit :** Par les sources secondaires seulement : Krishnamoorthy et Thomson 2004 attribuent à l'article la première proposition du test conditionnel de deux moyennes de Poisson (Krishnamoorthy et Thomson 2004, section 1, p. 24), dans lequel un compte, sachant le total des deux, suit une binomiale dont la probabilité de succès dépend des deux tailles d'échantillon et du rapport des moyennes (Krishnamoorthy et Thomson 2004, section 2, éq. 2.1, p. 25). Fay 2010 écrit la même loi avec les populations à risque et le rapport des taux (Fay 2010, sous « Poisson: two-sample », p. 55).
- **Utilisée dans Perf Sentinel pour :** le test conditionnel exact des tendances et de la confirmation des actions du Hub, `RateRatio.Compare` dans [`Recaps/RateRatio.cs`](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/PerfSentinelHub/Recaps/RateRatio.cs), [API-FR.md, Recap](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/docs/FR/API-FR.md#recap).

### Spiegelhalter 2005

- **Référence :** D. J. Spiegelhalter, "Handling over-dispersion of performance indicators", Quality and Safety in Health Care 14(5), p. 347-351, 2005. doi:10.1136/qshc.2005.013755
- **Statut :** revue à comité de lecture
- **Lecture :** texte intégral, le PDF publié sur PMC (PMC1744077) et son annexe en ligne, vérifié en 2026-12.
- **Établit :** Des indicateurs de performance peuvent varier plus que le seul hasard ne le prévoit, et ignorer cette surdispersion peut classer à tort de nombreux établissements comme anormaux (résumé, p. 347). Les ajustements multiplicatif et additif donnent tous deux des résultats raisonnables, et l'additif à effets aléatoires semble avoir un fondement conceptuel plus solide (résumé, p. 347). Le multiplicatif élargit les limites de contrôle de √φ autour d'une cible (figure 4, p. 350, et annexe, équation 3), φ étant la moyenne des carrés des résidus de Pearson (annexe, équation 2). Quand aucun ensemble d'établissements « in control » ne peut être choisi, φ doit être estimé par une technique robuste, par exemple sur des résidus winsorisés (sous « Estimating an over-dispersion factor », p. 349).
- **Utilisée dans Perf Sentinel pour :** l'élargissement par `√φ` de l'intervalle des tendances et de la confirmation, un ajustement multiplicatif (quasi-Poisson), `RateRatio.Dispersion` dans [`Recaps/RateRatio.cs`](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/PerfSentinelHub/Recaps/RateRatio.cs) du Hub, [LIMITATIONS-FR.md, ce qu'affirme une tendance](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/docs/FR/LIMITATIONS-FR.md#ce-quaffirme-une-tendance).
- **Ne soutient pas :** la procédure exacte du Hub, qui s'écarte de l'article. Le Hub divise le khi-deux par les degrés de liberté, avec un taux par période, garde φ à 1 au moins, ne winsorise pas les jours, et élargit un intervalle exact autour du rapport observé, sur l'échelle logarithmique. L'article divise par le nombre d'unités et élargit les limites de contrôle autour d'une cible. Il compare des établissements, laisse de côté le suivi dans le temps (p. 348) et préfère le modèle additif (p. 351).

<a id="detection-quality-and-developer-feedback"></a>

## Qualité de la détection et retours des développeurs

*Utilisé pour :* la détection et la précision observée des détecteurs dans le Hub.

### Bessey et al. 2010

- **Référence :** A. Bessey, K. Block, B. Chelf, A. Chou, B. Fulton, S. Hallem, C. Henri-Gros, A. Kamsky, S. McPeak, D. Engler, "A Few Billion Lines of Code Later: Using Static Analysis to Find Bugs in the Real World", Communications of the ACM 53(2), p. 66-75, 2010. doi:10.1145/1646353.1646374
- **Statut :** revue à comité de lecture
- **Lecture :** texte intégral, la version web sur cacm.acm.org pour les rubriques et le PDF publié, sur la page d'un coauteur à Stanford, pour les numéros de page, le code, les figures 1 et 2 et le tableau, vérifié en 2026-12. L'article paraît comme « Contributed Article » de CACM. La lettre de l'éditeur de CACM de mars 2009 ([Vardi 2009](https://cacm.acm.org/opinion/yes-it-can-be-done/)) dit que chaque soumission va à un éditeur associé qui supervise une relecture savante, et aucune trace de la relecture de cet article n'a été vue.
- **Établit :** Les utilisateurs de Coverity étiquettent les rapports d'erreur stockés comme vraies erreurs ou comme faux positifs, et le système est conçu pour réappliquer les étiquettes quand le même rapport revient à une analyse suivante (sous « Introduction », p. 69). Selon les auteurs, un utilisateur étiquette fausse une erreur qu'il ne comprend pas, si bien qu'une étiquette de faux positif peut cacher une vraie erreur (sous « False Positives », p. 75). Ils visent moins de 20 % de faux positifs pour les vérificateurs « stables » (sous « False Positives », p. 75). L'article est un retour d'expérience d'un éditeur de logiciel : des anecdotes et des objectifs, aucun taux de faux positifs mesuré (texte entier).
- **Utilisée dans Perf Sentinel pour :** la lecture du type `false_positive` et de la précision observée des détecteurs dans le Hub, avec le biais d'étiquetage qu'elle nomme, [LIMITATIONS-FR.md, ce qu'affirme la précision des détecteurs](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/docs/FR/LIMITATIONS-FR.md#ce-quaffirme-la-précision-des-détecteurs), [ACKNOWLEDGMENTS-FR.md, types d'acquittement](ACKNOWLEDGMENTS-FR.md#types-dacquittement).
- **Ne soutient pas :** le type `false_positive` comme mesure d'une erreur technique : de l'aveu même des auteurs, de vraies erreurs mal comprises sont étiquetées faux positifs (Bugs, False Positives). Ni un taux de faux positifs mesuré : l'article n'en donne aucun.

### Imtiaz et al. 2019

- **Référence :** N. Imtiaz, B. Murphy, L. Williams, "How Do Developers Act on Static Analysis Alerts? An Empirical Study of Coverity Usage", IEEE ISSRE 2019, p. 323-333. doi:10.1109/ISSRE.2019.00040
- **Statut :** conférence à comité de lecture
- **Lecture :** texte intégral, copie camera-ready des auteurs, vérifié en 2026-12.
- **Non lu :** la version IEEE.
- **Établit :** Les étiquettes de tri de Coverity séparent « False Positive », une alerte fausse par une limite de l'outil, et « Intentional », une alerte juste sur du code écrit ainsi exprès (section III.A). Dans cinq projets open source, 15,2 % à 56,5 % des alertes, selon le projet, étaient triées dans la base de défauts de Coverity (section III.C et tableau II).
- **Utilisée dans Perf Sentinel pour :** les trois types d'acquittement et la séparation entre `false_positive` et `intentional` dans la précision observée des détecteurs du Hub, [LIMITATIONS-FR.md, ce qu'affirme la précision des détecteurs](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/docs/FR/LIMITATIONS-FR.md#ce-quaffirme-la-précision-des-détecteurs), [ACKNOWLEDGMENTS-FR.md, types d'acquittement](ACKNOWLEDGMENTS-FR.md#types-dacquittement).
- **Ne soutient pas :** une précision sur l'ensemble des findings : les développeurs ne trient qu'une partie des alertes, et une alerte disparue n'est pas une alerte corrigée (section III.B).

### Sadowski et al. 2015

- **Référence :** C. Sadowski, J. van Gogh, C. Jaspan, E. Söderberg, C. Winter, "Tricorder: Building a Program Analysis Ecosystem", IEEE/ACM ICSE 2015, p. 598-608. doi:10.1109/ICSE.2015.76
- **Statut :** conférence à comité de lecture
- **Lecture :** texte intégral, la copie hébergée par Google Research, vérifié en 2026-12.
- **Non lu :** la version IEEE.
- **Établit :** Tricorder appelle faux positif effectif tout rapport pour lequel un utilisateur choisit de ne pas agir en vue de le résoudre, quelle que soit sa justesse technique (section III.A). Son taux « not useful » par analyseur divise les clics NOT USEFUL par les clics NOT USEFUL, PLEASE FIX et APPLY FIX, si bien qu'un finding sans aucun de ces trois clics n'y entre pas, et un taux de 10 % ou plus met l'analyseur sous surveillance (section IV.E).
- **Utilisée dans Perf Sentinel pour :** la précision observée des détecteurs dans le Hub, une part parmi les findings qui ont reçu un acquittement typé, `effective_rate` dans [API-FR.md, précision des détecteurs](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/docs/FR/API-FR.md#précision-des-détecteurs), [LIMITATIONS-FR.md, ce qu'affirme la précision des détecteurs](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/docs/FR/LIMITATIONS-FR.md#ce-quaffirme-la-précision-des-détecteurs), [ACKNOWLEDGMENTS-FR.md, types d'acquittement](ACKNOWLEDGMENTS-FR.md#types-dacquittement).
- **Ne soutient pas :** un intervalle pour le taux tiré des clics : l'article n'en donne aucun, et l'échantillon statistiquement fondé qu'il mentionne concerne la vérification manuelle avant le lancement (section IV.C).

<a id="reference-frameworks"></a>

## Référentiels

*Utilisé pour :* la correspondance RGESN et les équivalences des cartes à partager.

### Arcep, Arcom, ADEME 2024

- **Référence :** Arcep, Arcom, ADEME, *Référentiel général de l'écoconception des services numériques* (RGESN), version 2024. https://www.arcep.fr/uploads/tx_gspublication/referentiel_general_ecoconception_des_services_numeriques_version_2024.pdf
- **Statut :** guide institutionnel
- **Lecture :** quelques sections, le PDF français sur arcep.fr, vérifié en 2026-12.
- **Parties lues :** les p. 2 à 14 (introduction, critères) et les fiches pratiques 2.6, 3.2, 4.9, 4.10, 6.1, 6.5, 7.1 et 8.10.
- **Non lu :** les fiches pratiques des 70 autres critères.
- **Établit :** 78 critères d'écoconception (p. 5) répartis en 9 familles (p. 14), dans un document qui se dit non contraignant (p. 2) et fait de la publication d'une déclaration d'écoconception un prérequis pour se prévaloir de son application (p. 7). Parmi eux, une revue de conception et une revue de code qui visent à réduire l'impact environnemental (fiche 2.6, p. 44), une architecture qui adapte les ressources à la demande (fiche 3.2, p. 52), des requêtes serveur limitées pendant la saisie (fiche 4.9, p. 71), la saisie d'un formulaire validée sur le terminal de l'utilisateur (fiche 4.10, p. 72), un poids et un nombre de requêtes maximum par écran (fiche 6.1, p. 93), aucun chargement de ressources inutilisées (fiche 6.5, p. 98), un cache serveur pour les données les plus utilisées (fiche 7.1, p. 102), et des calculs et transferts asynchrones, quand ils peuvent attendre, décalés hors des pics d'électricité et d'infrastructure (fiche 8.10, p. 120).
- **Utilisée dans Perf Sentinel pour :** la correspondance entre détecteurs et critères `FindingType::rgesn_criteria()` dans `detect/mod.rs`, [METHODOLOGY-FR.md, correspondance RGESN 2024](METHODOLOGY-FR.md#correspondance-rgesn-2024), [SCHEMA-FR.md](SCHEMA-FR.md).
- **Ne soutient pas :** une affirmation de conformité (la correspondance est interprétative, comme le disent les docs).

### ADEME 2025

- **Référence :** ADEME, Base Carbone, version V23.6 (3 juillet 2025), Licence Ouverte 2.0, lignes 43256, 43791, 20682 et 27013. https://data.ademe.fr/datasets/base-carboner
- **Statut :** jeu de données
- **Lecture :** via `scripts/refresh-equivalences.py`, qui valide les lignes qu'il lit, vérifié en 2026-12.
- **Parties lues :** nom, total, unité, statut, lieu et validité des lignes 43256, 43791, 20682 et 27013, et la version du jeu de données.
- **Non lu :** les autres lignes et champs, et la documentation de la Base Carbone.
- **Établit :** Des facteurs d'émission pour la France continentale, un par ligne lue : le TGV (2022), une voiture à motorisation moyenne, un repas et un smartphone de plus de 5,5 pouces (champ `Total_poste_non_décomposé`, dans l'unité du champ `Unité_français`).
- **Utilisée dans Perf Sentinel pour :** les équivalences françaises des cartes à partager (`score/equivalence_data.rs`, `BASE_CARBONE_VINTAGE`), [SHARE-CARD-FR.md, équivalences](SHARE-CARD-FR.md#équivalences).

### DESNZ 2026

- **Référence :** UK Department for Energy Security and Net Zero, *Greenhouse gas conversion factors for company reporting*, 2026, version 1.2, Open Government Licence v3.0. https://www.gov.uk/government/collections/government-conversion-factors-for-company-reporting
- **Statut :** jeu de données
- **Lecture :** via `scripts/refresh-equivalences.py`, sur le fichier XLSX au format « flat », vérifié en 2026-12.
- **Parties lues :** le nom, l'unité et le facteur 2026 de quatre lignes : train national et voiture moyenne, chacun avec sa ligne amont.
- **Non lu :** les autres lignes du fichier, et les autres documents de la publication.
- **Établit :** Les facteurs de conversion britanniques, chacun avec sa part amont (well-to-tank), pour le train national par passager-km (colonne `GHG Conversion Factor 2026`, lignes `25_315_3147_11_1` et `26_911_3147_11_1`) et pour une voiture moyenne par km (même colonne, lignes `4_301_3074_4_1` et `26_904_3074_4_1`).
- **Utilisée dans Perf Sentinel pour :** les équivalences britanniques des cartes à partager (`score/equivalence_data.rs`, `DESNZ_VINTAGE`), [SHARE-CARD-FR.md, équivalences](SHARE-CARD-FR.md#équivalences).

### EPA 2024

- **Référence :** U.S. Environmental Protection Agency, *Greenhouse Gas Equivalencies Calculator*, calculs et références, révision d'octobre 2024, domaine public. https://www.epa.gov/energy/greenhouse-gas-equivalencies-calculator-calculations-and-references
- **Statut :** jeu de données
- **Lecture :** via `scripts/refresh-equivalences.py`, sur la page des calculs et références, vérifié en 2026-12. Cette page ne nomme pas sa révision. Octobre 2024 vient de l'[historique des révisions](https://www.epa.gov/energy/greenhouse-gas-equivalencies-calculator-revision-history) du calculateur, dont la dernière entrée porte ce facteur à la valeur lue.
- **Parties lues :** la section sur les miles parcourus par un véhicule à essence, et la dernière entrée de l'historique des révisions.
- **Non lu :** les autres équivalences de la page.
- **Établit :** Le CO2e par mile parcouru par un véhicule particulier américain moyen à essence (sous « Miles driven by the average gasoline-powered passenger vehicle »).
- **Utilisée dans Perf Sentinel pour :** les équivalences américaines des cartes à partager (`score/equivalence_data.rs`, `EPA_VINTAGE`), [SHARE-CARD-FR.md, équivalences](SHARE-CARD-FR.md#équivalences).

<a id="facteurs-de-jugement"></a>

## Chiffres

Chaque chiffre du moteur, avec sa valeur et les entrées sur lesquelles il repose. Une ligne `jugement` est un choix propre à Perf Sentinel : une source peut éclairer un jugement, elle n'en fixe pas la valeur. Une ligne `sourcé` tient sa valeur des entrées sur lesquelles elle repose.

- **Valeur affichée** est la valeur telle que l'écrit la documentation. **Valeur machine** est la valeur exacte dans l'unité du code, identique dans les deux registres : une valeur par constante, dans l'ordre de **Identifiant**. Un facteur s'écrit `(bas, haut)`, et `—` marque une ligne sans valeur unique.
- **Terme** situe le chiffre dans l'estimation (`E`, `I`, `PUE`, `M`, `réseau`) ou en dehors (`détection`, `modèle`).
- **Repose sur** liste les entrées qui fondent le chiffre. **Ne soutiennent pas** liste les entrées dont la ligne « Ne soutient pas » s'applique à lui. Un chiffre peut ne reposer sur aucune entrée et avoir pourtant des entrées qui ne le soutiennent pas.
- **CI** vaut `vérifié` quand `scripts/check_sources_registry.py` lit chaque constante dans son fichier Rust et la compare à **Valeur machine**. Elle vaut `non vérifié par la CI` pour une forme que le script ne sait pas lire : un bras de `match`, une valeur par défaut de structure, une chaîne, une ligne de table, un fichier du Hub ou la formule.

| Valeur affichée | Valeur machine | Identifiant | Fichier | Terme | Nature | Pourquoi | Repose sur | Ne soutiennent pas | CI |
|---|---|---|---|---|---|---|---|---|---|
| ×/÷10 | 10 | `K_E_IO_PROXY` | `score/uncertainty.rs` | E | jugement | Aucune étude ne valide un coefficient d'énergie par opération. Éclairé par [Moawad et al. 2026](#moawad-et-al-2026) et [Perdigão Batista et al. 2026](#perdigão-batista-et-al-2026). Le côté bas ne couvre pas tous les cas : dans l'OpenTelemetry Demo de [Perdigão Batista et al. 2026](#perdigão-batista-et-al-2026), l'énergie CPU revient à environ 27 mJ par requête d'utilisateur, moins du dixième des 0,36 J que ce proxy donne à une opération. Des opérations de système de fichiers, d'une autre sorte, ont coûté de 4 mJ à 1,9 J chacune selon la charge ([Sehgal et al. 2010](#sehgal-et-al-2010)). | [Moawad et al. 2026](#moawad-et-al-2026), [Perdigão Batista et al. 2026](#perdigão-batista-et-al-2026) | [Perdigão Batista et al. 2026](#perdigão-batista-et-al-2026), [Sehgal et al. 2010](#sehgal-et-al-2010) | vérifié |
| ×/÷2 | 2 | `K_E_IO_PROXY_CALIBRATED` | `score/uncertainty.rs` | E | jugement | La mesure d'étalonnage plus son extrapolation au trafic courant, sans source. | — | — | vérifié |
| bas ÷1,5, haut ×3,5 | (1.5, 3.5) | `K_E_RAPL` | `score/uncertainty.rs` | E | jugement | Aucune étude ne donne ce facteur. Le côté bas, l'erreur de RAPL dans son propre périmètre, est éclairé par [Hackenberg et al. 2015](#hackenberg-et-al-2015), [Jay et al. 2023](#jay-et-al-2023), [McCullough et al. 2011](#mccullough-et-al-2011), avec la réserve AMD tirée de [Schöne et al. 2021](#schöne-et-al-2021) et l'EPYC 7H12 de [Pasianotto et al. 2026](#pasianotto-et-al-2026) qui lit RAPL au-dessus de son BMC. Le côté haut combine cette erreur avec l'écart entre RAPL et la prise de [Guan et al. 2023](#guan-et-al-2023), ×3,3, contre 1,5 à 1,9 dans [HM Green IT Lab jss2025](#hm-green-it-lab-jss2025) et 1,3 à 2,4 dans [Pasianotto et al. 2026](#pasianotto-et-al-2026) : `exp(sqrt((ln 1.5)² + (ln 3.3)²))` ≈ 3,5. Il laisse de côté deux nœuds atypiques aux écarts plus grands, de ×2,0 à pleine charge à ×8,0 au repos avec les ventilateurs à plein régime ([Hackenberg et al. 2015](#hackenberg-et-al-2015)), et de ×5,2 à ×7,0 avec huit GPU au repos ([Jay et al. 2023](#jay-et-al-2023)). Il laisse aussi de côté environ ×5 sur une station de travail près du repos, pour le package seul, que Kepler lit par défaut ([Khan et al. 2018](#khan-et-al-2018)). | [Hackenberg et al. 2015](#hackenberg-et-al-2015), [Jay et al. 2023](#jay-et-al-2023), [McCullough et al. 2011](#mccullough-et-al-2011), [Schöne et al. 2021](#schöne-et-al-2021), [Guan et al. 2023](#guan-et-al-2023), [HM Green IT Lab jss2025](#hm-green-it-lab-jss2025), [Pasianotto et al. 2026](#pasianotto-et-al-2026) | [Hackenberg et al. 2015](#hackenberg-et-al-2015), [Jay et al. 2023](#jay-et-al-2023), [Schöne et al. 2021](#schöne-et-al-2021), [Raffin et al. 2025](#raffin-et-al-2025), [Pijnacker et al. 2025](#pijnacker-et-al-2025), [Manoledaki, Choochotkaew 2026](#manoledaki-choochotkaew-2026), [Guan et al. 2023](#guan-et-al-2023), [HM Green IT Lab jss2025](#hm-green-it-lab-jss2025), [Pasianotto et al. 2026](#pasianotto-et-al-2026) | vérifié |
| ×/÷1,5 | 1.5 | `K_E_REDFISH_BMC` | `score/uncertainty.rs` | E | jugement | Lecture au niveau du châssis. [Khan et al. 2018](#khan-et-al-2018) trouve les lectures IPMI imprécises d'une machine à l'autre, sans donner ce facteur. | [Khan et al. 2018](#khan-et-al-2018) | [Khan et al. 2018](#khan-et-al-2018) | vérifié |
| ×/÷2 | 2; (2, 2) | `K_E_CLOUD_SPECPOWER`, `HOST_MODELED` | `score/uncertainty.rs` | E | jugement | Aucun chiffre de précision n'existe pour le cloud SPECpower. Éclairé par [Moawad et al. 2026](#moawad-et-al-2026) et [McCullough et al. 2011](#mccullough-et-al-2011). Le côté haut ne couvre pas tous les cas : sur la c5 de [Davy 2021](#davy-2021), le CPU et la mémoire seuls, lus par RAPL, tirent ×2,8 le chiffre de la table embarquée au repos, ×2,1 à 20 % de charge et ×1,2 à pleine charge dans un test de charge du CPU, et le reste du serveur s'y ajoute. C'est un seul article d'entreprise, avec des tests courts : le facteur garde donc sa valeur, et sur une telle instance à faible charge la puissance réelle peut dépasser la borne haute. | [Moawad et al. 2026](#moawad-et-al-2026), [McCullough et al. 2011](#mccullough-et-al-2011) | [McCullough et al. 2011](#mccullough-et-al-2011), [SPECpower_ssj2008 results](#specpower_ssj2008-results), [Cloud Carbon Footprint 2026](#cloud-carbon-footprint-2026), [Etsy 2020](#etsy-2020), [Davy 2021](#davy-2021) | vérifié |
| 1,5 | 1.5 | `GENERIC_PUE` | `score/carbon.rs` | PUE | sourcé | La moyenne pondérée du PUE dans l'enquête de l'Uptime Institute, 1,54 en 2025, arrondie à une décimale. | [Uptime Institute 2025](#uptime-institute-2025) | — | vérifié |
| AWS 1,15 ; GCP 1,09 ; Azure 1,17 ; OVHcloud 1,24 ; Scaleway 1,375 ; `Outscale` et `Generic` prennent `GENERIC_PUE` | 1.15; 1.09; 1.17; 1.24; 1.375 | `Provider::pue` | `score/carbon.rs` | PUE | sourcé | Le PUE moyen que chaque fournisseur publie pour son propre parc : AWS pour 2024, Google sur douze mois, Microsoft et OVHcloud pour l'exercice 2025, Scaleway pour 2024. Scaleway ne dit pas comment sa moyenne est faite : la moyenne simple de son tableau est de 1,395, la moyenne pondérée par l'électricité d'environ 1,29 à 1,30. Une seule valeur sert à toutes les régions d'un fournisseur. | [AWS 2024](#aws-2024), [Google 2026](#google-2026), [Microsoft 2025](#microsoft-2025), [OVHcloud 2025](#ovhcloud-2025), [Scaleway 2025](#scaleway-2025) | — | non vérifié par la CI |
| ×/÷1,05 | 1.05 | `K_PUE_PROVIDER` | `score/uncertainty.rs` | PUE | jugement | La dispersion des campus de [Google 2026](#google-2026), étendue par analogie à tous les fournisseurs. Les chiffres des autres fournisseurs s'écartent davantage : de ÷1,07 à ×1,27 autour de 1,15 entre les régions d'AWS en 2024 ([AWS 2024](#aws-2024)), ×1,09 en Asie-Pacifique pour Microsoft ([Microsoft 2025](#microsoft-2025)), ×1,10 sur un site d'OVHcloud ([OVHcloud 2025](#ovhcloud-2025)), de ÷1,11 à ×1,09 chez Scaleway ([Scaleway 2025](#scaleway-2025)). Sur ces 44 régions et sites, le facteur en couvre 25. | [Google 2026](#google-2026) | [Google 2026](#google-2026) | vérifié |
| ×/÷1,3 | 1.3 | `K_PUE_GENERIC` | `score/uncertainty.rs` | PUE | jugement | [Uptime Institute 2024](#uptime-institute-2024) ne publie que des moyennes, sans dispersion. [Uptime Institute 2025](#uptime-institute-2025) en donne un point : 15 % des répondants déclarent 1,3 ou mieux, soit environ ×/÷1,3 pour une dispersion log-normale autour de 1,5. Aucune source ne donne le côté haut. | [Uptime Institute 2024](#uptime-institute-2024), [Uptime Institute 2025](#uptime-institute-2025) | [Uptime Institute 2024](#uptime-institute-2024) | vérifié |
| ×/÷1,2 | 1.2 | `K_I_REAL_TIME` | `score/uncertainty.rs` | I | jugement | Éclairé par [Tranberg et al. 2019](#tranberg-et-al-2019) : sur les trois réseaux européens dont le flux peut ne compter que la production (ES, FI, FR), les moyennes annuelles de production et de consommation s'écartent de 10 % au plus en 2017. [Fingrid open data](#fingrid-open-data) donne plus pour la Finlande d'autres années, jusqu'à ×1,25 en 2021, ce que le facteur ne couvre pas. Une valeur en direct supprime aussi l'écart entre annuel et horaire de [Miller et al. 2022](#miller-et-al-2022). Aucun des deux ne couvre les écarts horaires entre production et consommation, les réseaux hors d'Europe, ni le cycle de vie que les flux des opérateurs laissent de côté. | [Miller et al. 2022](#miller-et-al-2022), [Tranberg et al. 2019](#tranberg-et-al-2019) | — | vérifié |
| ×/÷1,35 | 1.35 | `K_I_HOURLY_PROFILE` | `score/uncertainty.rs` | I | jugement | [Miller et al. 2022](#miller-et-al-2022) appliqué par analogie à des profils journaliers moyens, sans couvrir les deux réseaux entièrement hydrauliques écartés de sa figure 2. | [Miller et al. 2022](#miller-et-al-2022) | [Miller et al. 2022](#miller-et-al-2022) | vérifié |
| ×/÷1,5 | 1.5 | `K_I_ANNUAL_TABLE` | `score/uncertainty.rs` | I | jugement | Éclairé par [Miller et al. 2022](#miller-et-al-2022) et [Tranberg et al. 2019](#tranberg-et-al-2019), sans couvrir le x1,8 de Tranberg, ni les deux réseaux entièrement hydrauliques écartés de la figure 2 de Miller et al., où la moyenne annuelle donne jusqu'à x2,8 l'inventaire horaire. | [Miller et al. 2022](#miller-et-al-2022), [Tranberg et al. 2019](#tranberg-et-al-2019) | [Tranberg et al. 2019](#tranberg-et-al-2019) | vérifié |
| `ember-2025` | ember-2025 | `CARBON_TABLE_VINTAGE` | `score/carbon_data.rs` | I | sourcé | Les lignes nationales de la table annuelle portent l'intensité d'Ember fondée sur la production, dernière année par pays. | [Ember 2025](#ember-2025) | [Ember 2025](#ember-2025) | non vérifié par la CI |
| ×/÷3 | 3 | `K_EMBODIED` | `score/uncertainty.rs` | M | jugement | Éclairé par l'enveloppe de configuration de [Boavizta](#boavizta), de x0,40 à x3,16, sans en couvrir le haut, et égal au facteur minimal que le [GHG Protocol 2011](#ghg-protocol-2011) suggère pour l'infrastructure. Il couvre le serveur, pas le débit de requêtes. Aucune source n'existe pour l'allocation par requête. | [Boavizta](#boavizta), [GHG Protocol 2011](#ghg-protocol-2011) | [Boavizta](#boavizta) | vérifié |
| ×/÷30 | 30 | `K_EMBODIED_DEFAULT_RATE` | `score/uncertainty.rs` | M | jugement | Éclairé par [Published request rates 2010-2026](#published-request-rates-2010-2026), un échantillon de commodité. Combiné à `K_EMBODIED` quand le coefficient est celui par défaut, soit environ ×/÷36. | — | [Published request rates 2010-2026](#published-request-rates-2010-2026) | vérifié |
| bas ÷1,5, haut ×3,5 | (1.5, 3.5) | `HOST_MEASURED` | `score/uncertainty.rs` | E | jugement | Un chiffre d'hôte Alumet est une lecture RAPL : il prend donc `K_E_RAPL`, voir cette ligne. | [Guan et al. 2023](#guan-et-al-2023), [HM Green IT Lab jss2025](#hm-green-it-lab-jss2025), [Pasianotto et al. 2026](#pasianotto-et-al-2026) | [Raffin et al. 2025](#raffin-et-al-2025), [Guan et al. 2023](#guan-et-al-2023), [HM Green IT Lab jss2025](#hm-green-it-lab-jss2025), [Pasianotto et al. 2026](#pasianotto-et-al-2026) | vérifié |
| bas ÷2, haut ×1 | (2, 1) | `HOST_DECLARED` | `score/uncertainty.rs` | E | jugement | Sans source. | — | — | vérifié |
| 1e-7 kWh par opération | 1e-7 kWh | `ENERGY_PER_IO_OP_KWH` | `score/carbon.rs` | E | jugement | Un ordre de grandeur, pas une valeur mesurée. Sa borne est `K_E_IO_PROXY`. | — | [Moawad et al. 2026](#moawad-et-al-2026), [Perdigão Batista et al. 2026](#perdigão-batista-et-al-2026), [Sehgal et al. 2010](#sehgal-et-al-2010) | vérifié |
| SELECT 0,5 ; INSERT 1,5 ; UPDATE 1,5 ; DELETE 1,2 ; autres 1,0 | 0.5; 1.5; 1.5; 1.2; 1.0 | `SQL_SELECT_COEFF`, `SQL_INSERT_COEFF`, `SQL_UPDATE_COEFF`, `SQL_DELETE_COEFF`, `SQL_OTHER_COEFF` | `score/carbon.rs` | E | jugement | Une heuristique, pas des mesures de banc d'essai. Aucune source ne mesure un coût par verbe SQL, et les seules estimations par verbe de ce registre, celles de [Lella et al. 2024](#lella-et-al-2024), ne suivent l'ordre de ces poids que dans un cas sur huit (MySQL et PostgreSQL). | — | [Tsirogiannis et al. 2010](#tsirogiannis-et-al-2010), [Xu et al. 2010](#xu-et-al-2010), [Lella et al. 2024](#lella-et-al-2024) | vérifié |
| HTTP sous 10 Ko 0,8 ; de 10 Ko à 1 Mo 1,2 ; au-delà de 1 Mo 2,0 | 0.8; 1.2; 2.0; 10240; 1048576 | `HTTP_SMALL_COEFF`, `HTTP_MEDIUM_COEFF`, `HTTP_LARGE_COEFF`, `HTTP_SMALL_THRESHOLD`, `HTTP_LARGE_THRESHOLD` | `score/carbon.rs` | E | jugement | La même heuristique que les poids SQL. | — | — | vérifié |
| messagerie 1,0 | 1 | `energy_coefficient::Messaging` | `score/carbon.rs` | E | jugement | Non pondérée exprès : le coefficient n'affirme rien. | — | [Kp et al. 2026](#kp-et-al-2026) | non vérifié par la CI |
| 0,04 kWh/Go | 4e-11 kWh/B | `DEFAULT_NETWORK_ENERGY_PER_BYTE_KWH` | `score/carbon.rs` | réseau | jugement | Une valeur prudente choisie dans la fourchette sourcée de 0,001 à 0,059 kWh/Go. | — | [Mytton et al. 2024](#mytton-et-al-2024) | vérifié |
| 0,001 kWh/Go | 1e-12 kWh/B | `NETWORK_ENERGY_PER_BYTE_KWH_LOW` | `score/carbon.rs` | réseau | sourcé | Le coefficient réseau de Cloud Carbon Footprint, appliqué par gigaoctet. | [Cloud Carbon Footprint 2026](#cloud-carbon-footprint-2026) | [Mytton et al. 2024](#mytton-et-al-2024) | vérifié |
| 0,059 kWh/Go | 5.9e-11 kWh/B | `NETWORK_ENERGY_PER_BYTE_KWH_HIGH` | `score/carbon.rs` | réseau | sourcé | L'intensité opérationnelle des réseaux du modèle Sustainable Web Design v4, une moyenne mondiale sur des réseaux entiers, réseaux d'accès compris. Nous la prenons comme le haut de la fourchette pour le trafic serveur entre régions, qui ne traverse aucun réseau d'accès. Ce n'est pas un plafond : deux opérateurs ont publié davantage, 0,07 kWh/Go en 2020 et 0,3 en 2019 ([Mytton et al. 2024](#mytton-et-al-2024)). | [Sustainable Web Design v4](#sustainable-web-design-v4) | [Sustainable Web Design v4](#sustainable-web-design-v4), [Mytton et al. 2024](#mytton-et-al-2024) | vérifié |
| bas ÷40 ; haut ×1,475 | (40, 1.475) | `FACTOR_TABLE` `transport` | `score/uncertainty.rs` | réseau | sourcé | La fourchette autour de la valeur par défaut de 0,04 kWh/Go : 0,04 divisé par les 0,001 kWh/Go de Cloud Carbon Footprint en bas, les 0,059 kWh/Go de Sustainable Web Design v4 divisés par 0,04 en haut. Elle encadre le trafic serveur entre régions, pas un appel qui traverse un réseau mobile. | [Cloud Carbon Footprint 2026](#cloud-carbon-footprint-2026), [Sustainable Web Design v4](#sustainable-web-design-v4) | [Mytton et al. 2024](#mytton-et-al-2024), [Sustainable Web Design v4](#sustainable-web-design-v4) | non vérifié par la CI |
| 0,001 gCO2 par requête | 0.001 gCO2 | `DEFAULT_EMBODIED_CARBON_PER_REQUEST_GCO2` | `score/carbon.rs` | M | jugement | Dérivé d'une empreinte de serveur, d'une durée de vie et d'un débit de requêtes supposés. L'allocation par requête n'a pas de source. | — | [Boavizta](#boavizta) | vérifié |
| 0,02 W/Go au repos ; 0,05 W/Go au maximum | 0.02; 0.05 W/GB | `DRAM_PREMIUM_W_PER_GB_IDLE`, `DRAM_PREMIUM_W_PER_GB_MAX` | `score/cloud_energy/table.rs` | E | jugement | Supplément DRAM des familles optimisées pour la mémoire. Aucune source publiée ne donne ces valeurs par Go, et Cloud Carbon Footprint ne publie pas de supplément par classe mémoire. | — | [Cloud Carbon Footprint coefficients 2026](#cloud-carbon-footprint-coefficients-2026) | vérifié |
| 24 valeurs horaires chacune, en gCO2/kWh : `ca-central-1` 12 à 14 ; `ap-northeast-1` 430 à 485 ; `ap-southeast-1` 472,7 à 511,7 ; `ap-south-1` 629,8 à 702,7 ; `sa-east-1` 83,6 à 105,3 | — | `FLAT_YEAR_PROFILES` | `score/carbon_profiles.rs` | I | jugement | Formes horaires estimées à la main, sans publication ni dérivation traçable. Les niveaux de `ca-central-1` et `sa-east-1` viennent de `MANUAL_CARBON_ROWS` dans `score/carbon.rs`. | — | — | non vérifié par la CI |
| `n_plus_one_threshold` 5, `window_duration_ms` 500, `slow_query_threshold_ms` 500, `slow_query_min_occurrences` 3, `slow_query_window_minutes` 15, `max_fanout` 20, `chatty_service_min_calls` 15, `pool_saturation_concurrent_threshold` 10, `serialized_min_sequential` 3 | — | `DetectionConfig::default` | `config/mod.rs` | détection | jugement | « Les seuils sont des jugements » ([design 04](design/04-DETECTION-FR.md#les-seuils-sont-des-jugements)). | — | — | non vérifié par la CI |
| `n_plus_one_sql_critical_max` 0 ; `n_plus_one_http_warning_max` 3 ; `n_plus_one_messaging_warning_max` 3 ; `io_waste_ratio_max` 0,30 | — | `ThresholdsConfig::default` | `config/mod.rs` | détection | jugement | Valeurs par défaut de la porte de qualité, sans source. | — | — | non vérifié par la CI |
| coefficient de variation 0,5 | 0.5 | `DEFAULT_MIN_CV` | `detect/sanitizer_aware.rs` | détection | jugement | Fixé d'après l'asymétrie des préjudices et un cas de labo, sans source. | — | — | vérifié |
| 0,75 et 0,80 | 0.75; 0.80 | `MIN_PERIOD_COVERAGE_FOR_OFFICIAL`, `LOW_TEMPORAL_COVERAGE_WARN_THRESHOLD` | `report/periodic/validator.rs` | modèle | jugement | Couverture exigée pour une divulgation officielle, et un avertissement informatif. Sans source. | — | — | vérifié |
| 2 et 10 | 2; 10 | `DISCLOSURE_N_PLUS_ONE_THRESHOLD`, `CRITICAL_OCCURRENCE_THRESHOLD` | `detect/n_plus_one.rs` | détection | jugement | Le seuil défendable le plus sensible pour la divulgation, et le seuil de sévérité critique. Sans source. | — | — | vérifié |
| `window_ms` 600000 ; `lag_threshold_ms` 5000 ; `min_co_occurrences` 5 ; `min_confidence` 0 ; `fdr_alpha` 0,05 ; `fdr_method` `bh` ; `max_tracked_pairs` 10000 ; `ingest_skew_ms` 60000 | — | `CorrelationConfig::default` | `detect/correlate_cross.rs` | détection | jugement | Valeurs par défaut du corrélateur entre traces, sans source. | — | — | non vérifié par la CI |
| 30000 ms et 200 sources | 30000; 200 | `STRATUM_MS`, `EXACT_MAX_SOURCES` | `detect/correlate_cross/stats.rs` | détection | jugement | La largeur de strate de 30 s empêche une rafale concentrée dans une strate de gonfler l'espérance de toute la fenêtre. Le programme dynamique exact s'applique jusqu'à 200 sources, une approximation normale avec correction de continuité prend le relais au-delà. | — | — | vérifié |
| 1000 opérations ; 10 et 0,1 | 1000; 10; 0.1 | `MIN_CALIBRATION_OPS`, `MAX_PLAUSIBLE_FACTOR`, `MIN_PLAUSIBLE_FACTOR` | `calibrate.rs` | E | jugement | « A judgement threshold, not a statistical bound ». | — | — | vérifié |
| IIS 2 ; 5 ; 10 et taux de gaspillage 0,10 ; 0,30 ; 0,50 | 2; 5; 10; 0.10; 0.30; 0.50 | `IIS_MODERATE`, `IIS_HIGH`, `IIS_CRITICAL`, `WASTE_RATIO_MODERATE`, `WASTE_RATIO_HIGH`, `WASTE_RATIO_CRITICAL` | `report/interpret.rs` | détection | jugement | Bandes d'interprétation, « heuristic, not empirical ». IIS 5 vaut `n_plus_one_threshold` et IIS 10 `CRITICAL_OCCURRENCE_THRESHOLD` par choix, le gaspillage 0,30 vaut `io_waste_ratio_max`. | — | — | vérifié |
| ratios 3 et 1,5 ; saturation 0,9 ; 2 incidents antérieurs ; part 0,5 ; facteur 2 | — | `HighIntensityRatio`, `MediumIntensityRatio`, `SaturationBoost`, `RecurrenceMinEarlier`, `RecurrenceHighShare`, `RecurrenceHighFactor` | Hub, [`Links/IncidentLinkRules.cs`](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/PerfSentinelHub/Links/IncidentLinkRules.cs) | détection | jugement | Règles de liaison des incidents du Hub, sans source. | — | — | non vérifié par la CI |
| 5 acquittements typés | 5 | `DetectorPrecision.MinTypedAcks` | Hub, [`Recaps/DetectorPrecision.cs`](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/PerfSentinelHub/Recaps/DetectorPrecision.cs) | détection | jugement | Acquittements typés qu'un détecteur doit réunir avant que le Hub n'affiche sa précision observée, [LIMITATIONS-FR.md, ce qu'affirme la précision des détecteurs](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/docs/FR/LIMITATIONS-FR.md#ce-quaffirme-la-précision-des-détecteurs). Un choix de la spécification, sans source. | — | — | non vérifié par la CI |
| 7 jours avant le jour où l'action a été terminée | 7 | `ActionConfirmation.PreDays` | Hub, [`Recaps/ActionConfirmation.cs`](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/PerfSentinelHub/Recaps/ActionConfirmation.cs) | détection | jugement | Les jours scellés auxquels la confirmation d'une action terminée compare les jours qui la suivent, sans source. | — | — | non vérifié par la CI |
| intervalle à 95 %, α 0,05 | 0.05 | `RateRatio.Compare` `alpha` | Hub, [`Recaps/RateRatio.cs`](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/PerfSentinelHub/Recaps/RateRatio.cs) | détection | jugement | Le risque du test des tendances et de la confirmation, la valeur par défaut que gardent les deux appelants : une tendance ne vaut hausse ou baisse que si l'intervalle à 95 % du rapport de taux est tout entier au-dessus ou au-dessous de 1, et une action terminée n'est confirmée que si sa borne haute est sous 1. Un niveau conventionnel, qu'aucune source ne fixe. | — | — | non vérifié par la CI |
| n ≥ ⌈ln(α/2) / ln(max(θ0, 1−θ0))⌉, 6 à expositions égales | — | `RateRatio.EnoughData` | Hub, [`Recaps/RateRatio.cs`](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/PerfSentinelHub/Recaps/RateRatio.cs) | détection | jugement | Le plus petit total de détections pour lequel le côté le plus lourd du partage peut atteindre α dans le test central : en dessous, aucun partage ne peut valoir hausse ou baisse, et la tendance vaut `not_enough_data`. Déduit de la p-value centrale de [Fay 2010](#fay-2010), appliqué aux tendances seulement. | [Fay 2010](#fay-2010) | [Gu et al. 2008](#gu-et-al-2008) | non vérifié par la CI |
| intervalle élargi ×/÷√φ sur l'échelle logarithmique autour du rapport observé, φ ≥ 1 | — | `RateRatio.Dispersion`, `RateRatio.Widen` | Hub, [`Recaps/RateRatio.cs`](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/PerfSentinelHub/Recaps/RateRatio.cs) | détection | jugement | Dispersion quasi-Poisson : φ est le khi-deux de Pearson des comptes journaliers contre le taux propre à chaque période, par degré de liberté, jamais sous 1, si bien que l'intervalle ne fait que s'élargir et que la p-value reste l'exacte. Un ajustement multiplicatif du genre que [Spiegelhalter 2005](#spiegelhalter-2005) juge praticable. Le facteur `√φ` et les résidus de Pearson sont dans l'article. La division par les degrés de liberté, le plancher à 1, l'absence de winsorisation et l'échelle logarithmique autour du rapport observé sont propres au Hub. | [Spiegelhalter 2005](#spiegelhalter-2005) | [Spiegelhalter 2005](#spiegelhalter-2005) | non vérifié par la CI |
| carbone = E × PUE × I + M | — | `carbon formula` | `score/carbon.rs` | modèle | sourcé | Le cadre SCI de la Green Software Foundation : les émissions opérationnelles, ici l'énergie multipliée par le PUE et l'intensité du réseau, plus les émissions embarquées M. | [Green Software Foundation 2024](#green-software-foundation-2024) | — | non vérifié par la CI |
| intervalle à 95 %, de la valeur ÷ k à la valeur × k, k = GSD² | ghg_lognormal_bounds_v3 | `UNCERTAINTY_MODEL` | `score/uncertainty.rs` | modèle | sourcé | La convention log-normale du guide d'incertitude du GHG Protocol : son intervalle géométrique approché à 95 % va de la moyenne ÷ GSD² à la moyenne × GSD², et son équation pour des entrées indépendantes donne la combinaison dans un terme. L'addition des bornes entre termes est une règle propre à Perf Sentinel. | [GHG Protocol 2011](#ghg-protocol-2011) | [GHG Protocol 2011](#ghg-protocol-2011) | non vérifié par la CI |

Les chemins de fichiers du moteur sont relatifs à `crates/sentinel-core/src/`.

## Corrections

Erreurs dans les citations ou les chiffres de Perf Sentinel, trouvées puis corrigées.

| Date ou version | Ce qui était publié | Ce qui est corrigé | Commit ou version |
|---|---|---|---|
| 0.8.7 (2026-06-10) | Une citation sur l'énergie des bases de données renvoyant à un article VLDB 2010 qui n'existe pas | Remplacée par l'article réel, [Xu et al. 2010](#xu-et-al-2010), ICDE 2010 | `5aeb5124` |
| 0.8.7 (2026-06-10) | La valeur par défaut de 0,04 kWh/Go présentée comme le milieu d'une fourchette attribuée à Mytton et al. 2024 et au modèle Sustainable Web Design, fourchette que l'article ne contient pas | La valeur par défaut est désormais une valeur prudente sous le chiffre de 0,059 kWh/Go de Sustainable Web Design v4 | `38048510` |
| 0.8.7 (2026-06-10) | Une intensité réseau du Shift Project mal citée | La valeur mal citée a été retirée. Les chiffres du Shift Project qui l'ont remplacée n'ont pas pu être vérifiés et sont retirés des docs | `38048510` |
| 0.8.7 (2026-06-10) | `GENERIC_PUE` à 1,2 | 1,5, la moyenne pondérée de l'enquête de l'Uptime Institute | `5861e648` |
| 0.8.7 | Un profil horaire de l'Allemagne figé à son niveau de 2022 (environ 431 gCO2eq/kWh) | Recalé au niveau 2024 d'Electricity Maps (environ 341) | CHANGELOG 0.8.7 |
| 0.8.7 | Les lignes Paris 56, São Paulo 62, Belgique 187 gCO2eq/kWh | Paris 41, São Paulo 96, Belgique 165 | CHANGELOG 0.8.7 |
| v0.25.5 (2026-10-02) | Le proxy I/O étiqueté « ~0.1 µWh per I/O op », faux d'un facteur 1000 | « ~0.1 mWh » | `079469c5` |
| v0.50.1 (2026-11-26) | Des poids par verbe SQL présentés comme tirés de bancs d'essai de serveurs de bases de données | « A heuristic, not benchmark measurements », et Tsirogiannis et al. 2010 n'est plus présenté comme fondant les poids par verbe | `0e6d0a15` |
| v0.50.1 (2026-11-26) | Un échantillonnage d'Alumet dit « measurably less error-prone », attribué à Raffin et al. | Retiré : l'article ne compare pas Alumet à Scaphandre. La citation donne désormais le DOI de TPDS 2025 | `0e6d0a15` |
| v0.50.1 (2026-11-26) | « RAPL captures roughly half to two thirds of the wall-plug power » | Remplacé par le seul point de mesure de WattScope, 30 à 40 % sur un serveur | `0e6d0a15` |
| v0.50.1 (2026-11-26) | DBJoules cité sous le titre de sa prépublication | Son titre et son DOI d'EASE 2024 | `0e6d0a15` |
| 2026-05-05 | Des notes de version attribuaient à Tsirogiannis et al. des coefficients par verbe et citaient une variance entre opérations pour DBJoules | Retiré des docs et du code. La formulation subsiste dans une ancienne entrée de CHANGELOG.md | `498929b2` |
| v0.50.2 (2026-12-03), puis 0.51.0 | Khan et al. 2018 cité pour une « reliable energy source », ses 1,7 à 4,3 % lus comme la précision de RAPL | Périmètre précisé : le chiffre est l'erreur d'une régression face à la puissance IPMI, et r = 0,99 vient d'une seule station | `48442eda`, puis `6ca35c92` |
| 0.51.0 (2026-12-06) | Une fourchette fixe de x2 autour de chaque chiffre carbone | Des bornes dérivées terme à terme | `5054561b` |
| 2026-12-16 | Les lecteurs RAPL du seul package (puissance active de Kepler, Alumet, Scaphandre) présentés comme laissant de côté la puissance au repos du nœud, leur part évitable proche de la part marginale | Ils laissent de côté l'énergie du package pendant le temps CPU inactif, chaque seconde active porte une part de la puissance au repos du package, et la part se situe sous l'économie marginale à faible charge et au-dessus à forte charge | `09d17365` |
| 2026-12-28 | Hackenberg et al. 2015 présentés comme ajustant la puissance alternative avec R > 0,9998 | L'article donne R² > 0,9998 (section IV, note 2) | `242078ae` |
| 2026-12-28 | Khan et al. 2018 cités comme si RAPL donnait sans réserve des « accurate enough results » | Les auteurs écrivent que RAPL peut en donner (section 8, p. 9:22) | `e5859d9f` |
| 2026-12-28 | Raffin et Trystram 2025 présentés comme ne remesurant pas RAPL face à un wattmètre | Ils n'évaluent pas à nouveau sa précision, mais emploient un wattmètre sur des portables pour trouver ce que couvre le domaine psys | `242078ae` |
| 2026-12-28 | Pijnacker et al. 2025 présentés comme jugeant « fundamental » les erreurs de Kepler par conteneur, et comme configurant Kepler avec les lectures iDRAC comme référence | Ils écrivent que ces erreurs « appear to be fundamental », et Kepler prenait la puissance de la plateforme dans le même iDRAC que la référence | `242078ae`, puis `e5859d9f` |
| 2026-12-28 | Les deux expériences du billet de la CNCF sur Kepler attribuées à des contributeurs d'organisations parties prenantes du projet | Le billet dit que des contributeurs du projet les ont dirigées, du CERN et de Red Hat, et rien sur le rôle de ces organisations | `242078ae` |
| 2026-12-28 | L'erreur de 10 à 14 % de McCullough et al. 2011 donnée pour les modèles par sous-système en général, et ses modèles du système entier dits « étalonnés » | C'est l'erreur sur les bancs multicœurs. Sur un seul cœur, les modèles du CPU se trompent de 2 à 6 %. Les modèles du système entier sont entraînés et testés sur deux moitiés des données des mêmes bancs (section 5.2) | `242078ae`, puis `e5859d9f` |
| 2026-12-28 | Des écarts-types de 10 à 16 points pour l'erreur sur le package dans Moawad et al. 2026, sans mention de l'étalonnage | 11 à 16 points (10,56 à 16,12 au tableau 2), pour des modèles étalonnés avec les services Kubernetes actifs. Avec ces services arrêtés, les modèles sous-estiment de 21 à 40 % (tableau 5) | `242078ae`, puis `e5859d9f` |
| 2026-12-28 | ×3,3 (Guan et al. 2023) présenté comme le plus grand écart observé entre RAPL et la prise, dans les raisons de `K_E_RAPL` | Trois sources donnent plus : jusqu'à ×8,0 (Hackenberg et al. 2015) et ×7,0 (Jay et al. 2023) sur deux nœuds atypiques, et environ ×5 pour le package seul sur une station de travail près du repos (Khan et al. 2018). Le facteur les laisse de côté. Sa valeur ne change pas | `0f9edc2c`, puis `363cf17d` |
| 2026-12-28 | Fieni et al. 2020 cités comme si SmartWatts estimait la puissance avec « less than 3.5 % of error on average » sans réserve | Les auteurs écrivent qu'il « can ensure » de telles estimations (section I, p. 1) | `7497ed19` |
| 2026-12-28 | Shen et al. 2013 présentés comme comptant la puissance des requêtes avec des erreurs d'au plus 11 % face à un wattmètre sur les machines mesurées | Aucune requête n'est mesurée directement. Le résumé annonce « no more than 11% errors », l'erreur d'une prédiction de la puissance du système pour de nouveaux mélanges de requêtes, sur une machine. La somme des énergies des requêtes se trompe d'au plus 9 % avec réétalonnage en ligne, et jusqu'à 35 ou 41 % sans, selon le modèle (section 4.2) | `7497ed19`, puis `de1a5194` |
| 2026-12-28 | Davy 2021 présenté comme concluant que les données SPECpower « would greatly underestimate » la puissance des instances c5 | L'auteur l'écrit sous la condition « if our measurements are not too wrong », et cite des processeurs qui ne correspondent pas exactement parmi les raisons possibles de l'écart (section 4.4) | `7497ed19`, puis `de1a5194` |
| 2026-12-28 | Miller et al. 2022 cités comme si des moyennes mensuelles ne réduisaient jamais sensiblement le biais d'une comptabilité annuelle | Les auteurs écrivent « in most cases » (résumé). Pour les bâtiments résidentiels, les moyennes mensuelles peuvent le réduire de plus de 50 % en moyenne (section 4.3) | `a3790814`, puis `c1583f3d` |
| 2026-12-28 | La plateforme ENTSO-E Transparency présentée comme publiant une production horaire pour les zones de dépôt des offres | La page lue donne la production par unité de temps du marché, sans en dire la durée, pour des pays, des zones de contrôle et des zones de dépôt des offres | `a3790814`, puis `c1583f3d` |
| 2026-12-28 | Le ratio de MAVIR présenté comme comptant du CO2 direct | L'export parle de gaz à effet de serre, rapportés à la production nationale brute, et ne dit pas s'ils sont directs | `a3790814`, puis `c1583f3d` |
| 2026-12-28 | Le `min` et le `max` de BoaviztAPI présentés comme ne couvrant que l'incertitude de configuration | Ils couvrent aussi d'autres valeurs par défaut, comme le lieu d'usage (documentation, sous « Error margin from default values »). L'étendue du carbone embarqué derrière `K_EMBODIED` vient de la configuration, et sa valeur ne change pas | `af980042`, puis `0da4eb99` |
| 2026-12-28 | La spécification SCI présentée comme permettant une intensité de réseau marginale à court terme, marginale à long terme ou moyenne | Pour une consommation raccordée à un réseau, elle dit que l'une des trois « shall be used », mesures fondées sur le marché exclues | `af980042`, puis `0da4eb99` |
| 2026-12-28 | La définition et la règle de déclaration de WBCSD 2023 citées p. 13 et p. 9 | Elles sont p. 14 et p. 10, et la règle est aussi dans la section 6.1.1, p. 40 | `af980042`, puis `0da4eb99` |
| 2026-12-28 | La somme des bornes entre termes présentée comme suivant le guide du GHG Protocol, dans REPORTING-FR.md | Le guide propage un total par les parts au carré de ses entrées, supposées indépendantes (p. 3). La somme est une règle propre à Perf Sentinel, et aucune borne ne change | `0da4eb99` |
| 2026-12-28 | Xu et al. 2010 présentés comme choisissant les plans de requête selon l'énergie estimée | Leur optimiseur met en balance la puissance et le temps estimés d'un plan, ce qui ne vaut son énergie que pour n = 1 (section IV.B) | `0da4eb99` |
| 2026-12-28 | Sehgal et al. 2010 cités pour l'écart entre Ext2 et XFS sans les réserves des auteurs, et pour une énergie par opération qui ne dépendrait pas du contenu de l'opération | Les essais d'Ext2 ont un écart-type « as high as 80% » après 30 exécutions, et en lecture seule XFS est 11 % derrière Ext2 (section 5.2) | `0da4eb99` |
| 2026-12-28 | Le test analytique de Donges et al. 2016 présenté, ici, dans design 04 et dans LIMITATIONS, comme supposant des fenêtres de coïncidence qui ne se chevauchent pas, et la saisonnalité commune désignée sans réserve comme cause de coïncidences | L'article demande des événements B typiquement bien plus espacés que la fenêtre (éq. 17), et écrit que la saisonnalité « could lead » à des coïncidences significatives (section 3, p. 15) | `ab0f2eb5`, puis `8dcc54a3` |
| 2026-12-28 | Fay 2010 cité pour une réduction de deux taux de Poisson à une binomiale sans sa condition, sous le numéro de la formule inverse | Elle vaut sachant le total des deux comptes, et l'équation 1 est la formule inverse, celle qui transpose l'intervalle (p. 55) | `ab0f2eb5` |
| 2026-12-28 | Gu et al. 2008 présenté comme simulant de 1 à 60 événements attendus, et comme recommandant le test W5 sans condition | De 1 à 60 est le taux d'événements γ1, égal au compte attendu de son groupe seulement à durées d'observation égales (section 4, p. 10). W5 est recommandé quand ρ dépasse 1, et deux tests sur des p-values approchées sinon (section 5.2, p. 14) | `ab0f2eb5` |
| 2026-12-28 | Spiegelhalter 2005 présenté sans réserve comme donnant à l'ajustement additif « un fondement conceptuel plus solide » | L'auteur écrit qu'il « appears to have » ce fondement (résumé, p. 347) | `ab0f2eb5` |
| 2026-12-28 | Le facteur EPA par mile présenté comme celui d'un véhicule particulier américain moyen | C'est celui du véhicule moyen à essence (sous « Miles driven by the average gasoline-powered passenger vehicle »). La valeur embarquée ne change pas | `959637cc` |
| 2026-12-28 | Imtiaz et al. 2019 présenté comme donnant la part des alertes triées, 15,2 % à 56,5 %, sans dire où | C'est la part des alertes triées dans la base de défauts de Coverity (section III.C). Un développeur peut corriger une alerte sans l'y trier (section III.A) | `8dcc54a3` |
| 2026-12-28 | La borne de transport de 0,059 kWh/Go présentée comme un plafond, et le défaut de 0,04 kWh/Go comme une borne haute pour le trafic serveur entre régions | La première est une moyenne mondiale sur des réseaux entiers, et deux opérateurs ont publié davantage, 0,07 kWh/Go chez Telefónica en 2020 et 0,3 chez Sprint en 2019 (Mytton et al. 2024, tableau 2 et section 4.1). Le second est un jugement de Perf Sentinel. Aucune des deux valeurs ne change | `176ddf29` |
| 0.32.0 à 0.58.3 (2026-12-29) | Le ratio de MAVIR lu comme des tCO2 par MWh, son unité étant dite imprimée nulle part | Les axes des graphiques portent « t/MW » et « t/15p » : d'après ces étiquettes, l'intensité était quatre fois trop basse. La valeur corrigée ne suit pas non plus le mix de production hongrois : le flux est suspendu, et les régions nommées `hu` ou `hu-central` prennent le chiffre annuel d'[Ember](#ember-2025) | `fefee7e8` |
