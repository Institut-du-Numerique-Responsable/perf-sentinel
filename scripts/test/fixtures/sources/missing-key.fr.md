# Sources scientifiques

## Lire une entrée

| Statut | Couvre |
|---|---|
| revue à comité de lecture | un article accepté par une revue après relecture |
| jeu de données | Ember, SPECpower_ssj2008 |

Une entrée suit ce gabarit.

    ### Khan et al. 2018

    - **Référence :** <auteurs>, "<titre>", <venue>, <année>.

## Ce que Perf Sentinel ne prétend pas savoir

### Une affirmation générale

[Alpha et al. 2020](#alpha-et-al-2020) ne soutient pas une affirmation générale.

<a id="energy-measurement"></a>

## Mesure de l'énergie

*Utilisé pour :* l'énergie E

### Alpha et al. 2020

- **Référence :** A. Alpha, B. Beta, "A title", Journal of Fixtures 1(2), 2020. doi:10.0000/fixture.1
- **Statut :** revue à comité de lecture
- **Lecture :** texte intégral, copie des auteurs, vérifié en 2026-12.
- **Établit :** Une phrase fidèle à la source (section 2, p. 4).
- **Utilisée dans Perf Sentinel pour :** `K_E_FIXTURE` dans `score/uncertainty.rs`, [ENERGY-FR.md](ENERGY-FR.md#sources).
- **Ne soutient pas :** une affirmation générale.

### Dão, Zeta 2022

- **Référence :** Dão et Zeta, une page de jeu de données. https://example.org/data
- **Statut :** jeu de données
- **Lecture :** via `scripts/refresh-fixture.py`, vérifié en 2026-12.
- **Parties lues :** la colonne `value`.
- **Non lu :** les autres colonnes.
- **Établit :** Un tableau de valeurs (colonne `value`).
- **Utilisée dans Perf Sentinel pour :** la constante `FIXTURE_TABLE`.

<a id="statistics"></a>

## Statistiques

Aucune entrée pour l'instant.

## Facteurs de jugement

Ces valeurs sont des choix de Perf Sentinel.
