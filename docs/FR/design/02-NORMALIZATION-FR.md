# Normalisation : SQL et HTTP

La normalisation est la deuxième étape du pipeline. Elle transforme les `SpanEvent` bruts en `NormalizedEvent` en extrayant un template (requête paramétrée ou pattern d'URL) et les valeurs concrètes des paramètres.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/diagrams/svg/ingestion_fr_dark.svg">
  <img alt="Détection automatique de format" src="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/diagrams/svg/ingestion_fr.svg">
</picture>

## Pourquoi ne pas utiliser `sqlparser` ?

Le crate [sqlparser](https://docs.rs/sqlparser/) est un parseur SQL complet qui construit un AST. Nous avons choisi un tokenizer maison à la place :

- **Taille du binaire :** un parseur complet et ses grammaires de dialectes ajoutent du code au binaire release. Perf Sentinel cible < 15 Mo au total.
- **Poids des dépendances :** sqlparser amène des crates supplémentaires et augmente le temps de compilation.
- **Pas de dialecte requis :** sqlparser nécessite de spécifier un dialecte SQL (PostgreSQL, MySQL, etc.). Notre tokenizer produit un template pour tous les dialectes car il ne remplace que les littéraux : il n'a jamais besoin de comprendre la structure de la requête. Le moteur nommé par `db.system` n'ajuste que les règles de guillemets (chaînes MySQL entre guillemets doubles, échappements par barre oblique inverse), et un moteur inconnu reçoit la lecture qui protège les données.
- **Performance :** un parseur complet construit un AST que nous jetterions immédiatement. Notre tokenizer en une seule passe traite l'entrée en O(n) sans structure de données intermédiaire.
- **Simplicité :** quelques centaines de lignes de code vs un parseur complet et ses grammaires de dialectes.

Le compromis est documenté dans [LIMITATIONS-FR.md](../LIMITATIONS-FR.md) : les délimiteurs et mots-clés sur lesquels le tokenizer agit (guillemets, `$`, chiffres, `IN`) doivent être en ASCII, le contenu des littéraux peut être en UTF-8 quelconque, et il ne réalise pas d'analyse sémantique. Il prend en charge les CTEs, les identifiants entre guillemets doubles, les chaînes dollar-quoted PostgreSQL et les instructions `CALL`.

Cette propriété (ne jamais comprendre la structure de la requête) suffit pour toutes les étapes du pipeline. Chaque détecteur (`n_plus_one`, `redundant`, `fanout`, …) et le classifieur `sanitizer_aware` raisonnent sur la *forme de la trace* (nombre d'occurrences, variance temporelle, ordonnancement des spans, scope d'instrumentation ORM) et sur l'*empreinte* de la requête, jamais sur sa grammaire interne. Une analyse SQL structurelle ne serait rentable que si Perf Sentinel pivotait vers de l'analyse statique de requête isolée (une autre catégorie de produit), et même là un plan `EXPLAIN` vaut mieux que re-parser le texte journalisé.

Le tokenizer est aussi *total*. Il produit toujours un template, construit au mieux, même sur du SQL tronqué ou de dialecte inconnu (cf. la gestion des littéraux non terminés), là où un vrai parseur rejette une entrée qu'il ne sait pas analyser. Comme le SQL des traces est ce qu'un driver a bien voulu journaliser, un parseur strict aurait de toute façon besoin de ce tokenizer comme repli.

## Tokenizer SQL : machine à états en une seule passe

`normalize_sql()` traite la requête octet par octet à travers six états. `normalize_sql_for(query, db_system)` fait tourner la même machine, en lisant `"` comme un guillemet de chaîne quand `db_system` vaut `mysql` ou `mariadb`. Le pipeline passe le `db.system` du span, `mysql-stat` passe `mysql` et `pg-stat` passe `postgresql` :

| État              | Déclencheur (entrée)         | Action                                                | Déclencheur (sortie)                     |
|-------------------|------------------------------|-------------------------------------------------------|------------------------------------------|
| **Normal**        | Défaut / fin de littéral     | Accumule dans le template                             | `'`, `"`, `` ` ``, `$$`/`$tag$`, ou chiffre isolé |
| **InString**      | Guillemet ouvrant `'`, ou `"` sur MySQL/MariaDB | Accumule dans `current_value`, saute l'octet qui suit un `\` qui échappe | Même guillemet, ni doublé ni échappé |
| **InNumber**      | Chiffre isolé                | Accumule chiffres/point, puis une suite hexadécimale après `0x` ou un exposant (`e`, signe facultatif, chiffres) | Non-chiffre, deuxième point, ou fin de la suite hexadécimale ou de l'exposant |
| **InDoubleQuote** | Guillemet double ouvrant `"`, autres moteurs | Laisse passer dans le template (identifiant préservé) | Guillemet double fermant `"` |
| **InBacktick** | Accent grave ouvrant `` ` `` (identifiant MySQL) | Laisse passer dans le template (identifiant préservé) | Accent grave fermant `` ` `` |
| **InDollarQuote** | `$$` ou `$tag$`              | Accumule le corps dans `current_value`, émet un `?`   | `$$` / `$tag$` correspondant             |

Le rôle d'échappement de la barre oblique inverse dans **InString** est fixé à l'ouverture de la chaîne. Les moteurs de `STANDARD_STRING_SYSTEMS` (PostgreSQL, CockroachDB, Vertica, SQL Server, Oracle, DB2, SQLite, H2, HSQLDB, Derby, Trino, Presto, Teradata) suivent la norme et n'échappent que dans une chaîne `E'...'`, un `E` ou `e` juste avant le guillemet sans octet d'identifiant devant lui. Tout autre moteur, y compris MySQL, MariaDB et un moteur non nommé, échappe dans toutes les chaînes. Pour un moteur inconnu, c'est le côté qui protège les données : un échappement manqué ferme la chaîne trop tôt et fait fuiter la suite dans le template, alors qu'un échappement en trop ne fait que masquer plus que nécessaire. Le paramètre garde l'échappement tel qu'écrit.

### Optimisation batch `push_str`

Au lieu de pousser les caractères un par un avec `template.push(b as char)`, le tokenizer suit un index `normal_start` :

```rust
// À l'entrée dans InString ou InNumber :
if i > normal_start {
    template.push_str(&query[normal_start..i]);
}
// Au retour en Normal :
normal_start = i;
// À la fin de l'entrée (toujours en Normal) :
template.push_str(&query[normal_start..len]);
```

Cela regroupe les séquences contiguës en état Normal en un seul appel `push_str`. Pour une requête typique comme `SELECT * FROM player WHERE game_id = 42`, le préfixe `SELECT * FROM player WHERE game_id = ` est envoyé en un seul appel au lieu de 38 appels `push` individuels.

L'[implémentation de `String::push_str` en Rust](https://doc.rust-lang.org/src/alloc/string.rs.html) copie les octets avec `memcpy`, ce qui est significativement plus rapide que des appels `push` répétés qui vérifient chacun la capacité et réallouent potentiellement.

### Saut de regex pour les listes IN

La plupart des requêtes SQL ne contiennent pas de clauses `IN (...)`. Le tokenizer suit si le mot-clé `IN` apparaît :

```rust
if !has_in_list
    && (b == b'I' || b == b'i')
    && i + 1 < len
    && (bytes[i + 1] == b'N' || bytes[i + 1] == b'n')
    && (i == 0 || bytes[i - 1].is_ascii_whitespace())
    && (i + 2 >= len || !bytes[i + 2].is_ascii_alphanumeric())
{
    has_in_list = true;
}
```

Si `has_in_list` est faux après la boucle principale, la passe regex post-traitement (`IN_LIST_RE.replace_all`) est entièrement sautée. Les requêtes sans clause IN ne passent jamais par la regex.

### Optimisation `Cow::Borrowed`

Quand la regex s'exécute mais ne fait aucun remplacement (ex. `IN (?)` est déjà réduit), `Regex::replace_all` retourne `Cow::Borrowed`. Le code vérifie cela :

```rust
let template = if has_in_list {
    match IN_LIST_RE.replace_all(&template, "IN (?)") {
        Cow::Borrowed(_) => template,    // pas d'allocation
        Cow::Owned(s) => s,              // une allocation
    }
} else {
    template                              // pas de regex du tout
};
```

### `LazyLock` pour la regex

La regex `IN_LIST_RE` est compilée une seule fois via [`std::sync::LazyLock`](https://doc.rust-lang.org/std/sync/struct.LazyLock.html) (stable depuis Rust 1.80) :

```rust
static IN_LIST_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)IN\s*\(\s*\?(?:\s*,\s*\?)*\s*\)").unwrap()
});
```

`LazyLock` est préféré à la macro `lazy_static!` car il est dans `std` : aucune dépendance externe nécessaire.

### Autres micro-optimisations

- **`String::with_capacity(query.len())`** : pré-alloue le template pour éviter la réallocation dans le cas courant où le template est légèrement plus court que l'entrée.
- **`std::mem::take(&mut current_value)`** : déplace la valeur littérale accumulée dans `params` sans cloner, remplaçant `current_value` par un `String` vide sur place. C'est un transfert de propriété à coût zéro.
- **`is_identifier_byte_before()`** : vérifie si l'octet avant un chiffre est alphanumérique ou underscore, empêchant les chiffres dans les identifiants (`player2`, `col_1`) d'être mal interprétés comme des littéraux numériques.

## Normaliseur HTTP

### Vérification UUID codée à la main

Le normaliseur HTTP remplace les segments de chemin UUID par `{uuid}`. Au lieu d'utiliser une regex, la vérification est codée à la main :

```rust
fn is_uuid(s: &str) -> bool {
    if s.len() != 36 { return false; }
    let b = s.as_bytes();
    b[8] == b'-' && b[13] == b'-' && b[18] == b'-' && b[23] == b'-'
        && b.iter().enumerate().all(|(i, &c)| {
            matches!(i, 8 | 13 | 18 | 23) || c.is_ascii_hexdigit()
        })
}
```

**Pourquoi codé à la main ?** Cette fonction est appelée sur chaque segment de chemin de chaque URL HTTP dans le pipeline. Une regex compilée (`Regex::is_match`) fait tourner le moteur regex à chaque appel. La vérification codée à la main consiste en une vérification de longueur (rejet rapide pour >99% des segments), quatre comparaisons d'octets pour les positions des tirets et une seule passe pour les chiffres hexadécimaux.

### Segments en forme d'identifiant

En plus des segments numériques et des UUID à tirets, deux formes deviennent `{id}`, parce qu'elles donnaient sinon un template par valeur :

- Une chaîne hexadécimale d'au moins 16 caractères avec un chiffre, quelle que soit la casse : un UUID sans tirets, un `ObjectId` Mongo, une empreinte SHA. Aucun mot de chemin aussi long n'emploie que les lettres `a` à `f`.
- Un code alphanumérique en majuscules d'au moins 4 caractères, comme un numéro de dossier (`K7QX2P`) ou de facture (`INV2024001`). Lettres et chiffres doivent alterner au moins deux fois, ou les chiffres se suivre sur 6 positions. Les mots fixes formés d'un préfixe et d'un petit nombre (`UTF8`, `H264`, `X509`, `SHA256`, `ISO8601`, `ED25519`) restent, comme les mots de chemin en minuscules (`v2`, `oauth2`) et les segments tout en lettres (`CSV`). En contrepartie, un identifiant dont lettres et chiffres forment deux blocs (`ORD12345`, `QWERT7`) reste tel quel, et un mot fixe qui alterne deux fois (`AES256GCM`, `UTF16LE`, `I18N`) devient `{id}`. Dans un chemin d'URL, les mots fixes sont bien plus souvent en minuscules, et ceux-là ne sont jamais des codes.

Aucune des deux règles n'a de borne de longueur, comme pour un segment numérique. La règle des codes ne s'applique pas aux cibles RPC (`service/method`, reconnues à l'absence de slash initial, de `scheme://` et de `host:port`) : un nom d'IDL comme `WAFV2` n'est jamais une valeur propre à un appel. Les identifiants en minuscules ou à casse mixte qui ne sont pas hexadécimaux ne sont pas couverts : les distinguer des mots de chemin demande plus qu'une vérification d'octets.

`source.endpoint` reçoit le même masquage là où l'ingestion OTLP, Jaeger ou Zipkin retombe sur un attribut d'URL (`url.path`, `http.target`, `http.url`, `url.full`) faute de `http.route` : `/dossiers/K7QX2P` et `/dossiers/R4TN8W` partagent alors une signature d'acquittement. Seul ce repli masque. Un template `http.route` fait autorité, et le masquer fondrait `/rest/api/2/issue/{key}` et `/rest/api/3/issue/{key}` en un seul endpoint, si bien qu'acquitter l'un ferait taire l'autre. Une destination de consumer et le `source.endpoint` d'une entrée au format natif sont gardés pour la même raison. `diff` compare une fois de plus, sous leur forme masquée, les findings et les endpoints restés sans correspondance : une baseline écrite avant le masquage se compare donc toujours proprement, sans fondre les routes numérotées qui correspondaient exactement.

### `split_origin` et regroupement conscient du host

```rust
fn split_origin(target: &str) -> (Option<&str>, &str) {
    match target
        .strip_prefix("http://")
        .or_else(|| target.strip_prefix("https://"))
    {
        Some(rest) => match rest.find('/') {
            Some(idx) => (Some(&rest[..idx]), &rest[idx..]),
            None => (Some(rest), "/"),
        },
        None => (None, target),
    }
}
```

Cela sépare l'autorité du chemin sans inclure le crate [url](https://docs.rs/url/) (~50 Ko de surcoût binaire). La fonction gère `http://`, `https://` et les chemins nus (`/api/foo`, qui n'ont pas d'autorité).

Le host de l'appelé est ensuite gardé dans le template pour les appels adressés par DNS (`GET user-svc/api/foo`) et retiré pour les autorités en IP littérale. `host_group_prefix` classe l'autorité. Une IPv4 en décimal pointé ou une IPv6 littérale entre crochets est une adresse de réplique derrière un répartiteur de charge et est retirée, donc les pods d'un même service continuent de se regrouper dans un seul template. Un nom d'hôte DNS est mis en minuscules, dépouillé de son userinfo RFC 3986 et de son port, puis préfixé au chemin.

Garder le host empêche deux appels au même chemin sur des backends différents (`http://ms-a/x`, `http://ms-b/x`) de fusionner en un seul template et de lever un faux `redundant_http`. Comme la signature du finding hache le template (`acknowledgments::compute_signature`), la signature d'ack d'un finding HTTP sortant dépend du host de l'appelé.

### Templates d'URL enregistrés

Un événement HTTP peut porter le template d'URL que son instrumentation a enregistré, `SpanEvent.url_template` : l'attribut OpenTelemetry `url.template`, à défaut le tag Micrometer Observation `uri` d'un span client (voir [Conversion OTLP](./06-INGESTION-AND-DAEMON-FR.md#conversion-otlp)). Le masquage des chemins ne reconnaît que des formes d'identifiant, donc `/users/alice` et `/users/bob` donnent deux templates, et une boucle N+1 sur des noms ne forme jamais de groupe. Le template enregistré nomme la variable à la place.

`normalize_http_with_template` prend la forme du chemin dans le template, et le host et les paramètres dans l'URL brute, qui reste le `target` de l'événement :

- Le host est gardé ou retiré comme `host_group_prefix` le décide pour l'URL brute, donc deux services qui exposent un même chemin restent séparés.
- Le template perd sa partie requête, et ses segments sont alignés sur les derniers segments du chemin brut. Micrometer enregistre la chaîne donnée à `.uri(...)` sans la `baseUrl` du client, donc `http://svc/api/v1` suivi de `/users/{id}` donne un chemin brut plus long que le template. Les segments de tête en plus restent devant le template, masqués.
- Un segment qui contient `{`, ou un segment `:name` dans le style Express que montrent aussi les exemples de la semconv `url.template`, est une variable : il reste tel qu'écrit et le segment brut devient un paramètre. Un segment littéral doit égaler son segment brut une fois les deux masqués, ce qui permet aussi à un template construit par concaténation (`/users/42`) de correspondre à `/users/43`.
- Les paramètres sont ceux de la requête brute, puis chaque segment brut aligné sur une variable ou masqué, dans l'ordre du chemin. La règle N+1 les compte, c'est pourquoi le template ne remplace pas `target`.

Un template qui n'est pas un chemin, contient un caractère d'espacement, compte plus de segments que le chemin brut, ou dont un littéral diffère de l'URL ne décrit pas cet appel, et l'événement revient à `normalize_http`. Un événement sans template est normalisé comme avant, donc les templates et les signatures des spans de l'agent OpenTelemetry ne bougent pas. Les findings d'un service dont les spans portent un template changent une fois de signature, puisque la signature hache le template. La sortie est un point fixe de `remask_http_template`, le remasquage appliqué aux anciens rapports : les segments littéraux et de tête sont déjà masqués, et une `{variable}` ou une `:variable` n'a pas la forme d'un identifiant.

### Limite de paramètres de requête

Les paramètres de requête sont retirés du template URL et collectés dans `params`. La collection est plafonnée à 100 paramètres via `.take(100)` pour prévenir les allocations mémoire illimitées depuis des URLs aux query strings démesurées construites par un attaquant. Les paramètres de requête ne faisant pas partie du template normalisé, les paramètres au-delà de 100 ne sont pas extraits.

### Pré-allocation

```rust
let mut result = String::with_capacity(path.len() + 8);
```

Le `+ 8` tient compte du plus long remplacement (`{uuid}` = 6 caractères, remplaçant un UUID de 36 caractères). Cela évite la réallocation dans le cas courant où les remplacements raccourcissent le chemin.

## Dispatcher de normalisation

La fonction `normalize()` redirige selon `event_type` :

```rust
pub fn normalize(event: SpanEvent) -> NormalizedEvent {
    match event.event_type {
        EventType::Sql => { /* sql::normalize_sql(...) */ }
        EventType::HttpOut => { /* http::normalize_http_with_template(...), sinon http::normalize_http(...) */ }
        EventType::Messaging => { /* "{operation} {target}", sans params */ }
    }
}
```

Le bras messaging ne normalise rien : un nom de topic ou de file est déjà un template, sans partie variable à extraire. Le faire passer par `normalize_http` masquerait les segments numériques en `{id}` et retirerait l'identifiant de compte d'un ARN de file SQS, fusionnant deux comptes AWS dans un seul template. La seule transformation appliquée vit dans `sanitize_span_event`, pas ici. Une destination qui comporte un schéma (`amqp://user:pass@host/q`) se voit retirer ses identifiants et sa chaîne de requête, car contrairement à SQL et HTTP ce bras n'a aucun parseur entre une chaîne fournie par l'opérateur et le template du finding. Une destination sans schéma est laissée intacte, octet pour octet, puisque `@` et `#` sont autorisés dans un nom de file (`ORDERS@QM1`, `logs.#`) et que les réécrire fusionnerait des destinations distinctes.

`normalize_all()` est un simple `events.into_iter().map(normalize).collect()`. Le `into_iter()` consomme le vecteur d'entrée et chaque `SpanEvent` est déplacé (pas cloné) dans le normaliseur.

## Défense en profondeur

**Troncature des requêtes.** `normalize_sql` tronque l'entrée à `MAX_QUERY_LEN` (64 Ko) avant le traitement pour empêcher le tokenizer à états de tourner sur des entrées démesurées construites par un attaquant. La troncature utilise `floor_char_boundary` pour éviter de couper des caractères UTF-8 multi-octets. C'est une deuxième couche après les limites de champs de `sanitize_span_event` appliquées à la frontière d'ingestion.
