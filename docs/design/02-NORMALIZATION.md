# Normalization: SQL and HTTP

Normalization is the second pipeline stage. It transforms raw `SpanEvent`s into `NormalizedEvent`s by extracting a template (parameterized query or URL pattern) and the concrete parameter values.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/diagrams/svg/ingestion_dark.svg">
  <img alt="Auto-format detection" src="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/diagrams/svg/ingestion.svg">
</picture>

## Why not use `sqlparser`?

The [sqlparser](https://docs.rs/sqlparser/) crate is a full SQL parser that builds an AST. We chose a homemade tokenizer instead:

- **Binary size:** a full parser and its dialect grammars add code to the release binary. Perf Sentinel targets < 15 MB total.
- **Dependency weight:** sqlparser pulls in additional crates and increases compile time.
- **No dialect required:** sqlparser requires specifying a SQL dialect (PostgreSQL, MySQL, etc.). Our tokenizer produces a template for any dialect because it only replaces literals and never needs to understand query structure. The engine named in `db.system` only adjusts quoting rules (MySQL double-quoted strings, backslash escapes), and an unknown engine gets the privacy-safe reading.
- **Performance:** a full parser builds an AST we would immediately discard. Our single-pass tokenizer processes input in O(n) with no intermediate data structure.
- **Simplicity:** a few hundred lines of code vs a full parser and its dialect grammars.

The trade-off is documented in [LIMITATIONS.md](../LIMITATIONS.md): the delimiters and keywords the tokenizer acts on (quotes, `$`, digits, `IN`) must be ASCII, while literal content can be any UTF-8, and it does not perform semantic analysis. It supports CTEs, double-quoted identifiers, PostgreSQL dollar-quoted strings and `CALL` statements.

This "never understands query structure" property is sufficient for every stage of the pipeline. Every detector (`n_plus_one`, `redundant`, `fanout`, …) and the `sanitizer_aware` classifier reason over *trace shape* (occurrence counts, timing variance, span ordering, ORM instrumentation scope) and the query *fingerprint*, never the SQL's internal grammar. Structural SQL analysis would only pay off if Perf Sentinel pivoted into single-query static analysis (a different product category), and even then an `EXPLAIN` plan beats re-parsing the logged text.

The tokenizer is also *total*. It always emits a best-effort template, even on truncated or unknown-dialect SQL (see the unterminated-literal handling), whereas a real parser rejects input it cannot parse. Since trace SQL is whatever a driver happened to log, a strict parser would need this tokenizer as a fallback anyway.

## SQL tokenizer: single-pass state machine

`normalize_sql()` processes the query byte-by-byte through six states. `normalize_sql_for(query, db_system)` runs the same machine, reading `"` as a string quote when `db_system` is `mysql` or `mariadb`. The pipeline passes the span's `db.system`, `mysql-stat` passes `mysql` and `pg-stat` passes `postgresql`:

| State             | Trigger (enter)          | Action                                             | Trigger (exit)                              |
|-------------------|--------------------------|----------------------------------------------------|---------------------------------------------|
| **Normal**        | Default / end of literal | Accumulate into template                           | `'`, `"`, `` ` ``, `$$`/`$tag$`, or standalone digit |
| **InString**      | Opening `'`, or `"` on MySQL/MariaDB | Accumulate into `current_value`, skip the byte after an escaping `\` | Same quote, not doubled or escaped |
| **InNumber**      | Standalone digit         | Accumulate digits/dot, then a `0x` hex run or an exponent (`e`, optional sign, digits) | Non-digit, second dot, or end of the hex run or exponent |
| **InDoubleQuote** | Opening `"`, other engines | Pass through into template (identifier preserved) | Closing `"`                              |
| **InBacktick** | Opening `` ` `` (MySQL identifier) | Pass through into template (identifier preserved) | Closing `` ` `` |
| **InDollarQuote** | `$$` or `$tag$`          | Accumulate body into `current_value`, emit one `?` | Matching `$$` / `$tag$`                     |

Whether a backslash escapes inside **InString** is decided when the string opens. The engines of `STANDARD_STRING_SYSTEMS` (PostgreSQL, CockroachDB, Vertica, SQL Server, Oracle, DB2, SQLite, H2, HSQLDB, Derby, Trino, Presto, Teradata) follow the standard and escape only in an `E'...'` string, an `E` or `e` right before the quote with no identifier byte before it. Every other engine, MySQL, MariaDB and an unnamed one included, escapes in every string. For an unknown engine this is the privacy-safe side: a missed escape closes the string early and leaks the rest of it into the template, while a wrong one only masks more than needed. The param keeps the escape as written.

### Batch `push_str` optimization

Instead of pushing characters one at a time with `template.push(b as char)`, the tokenizer tracks a `normal_start` index:

```rust
// On entering InString or InNumber:
if i > normal_start {
    template.push_str(&query[normal_start..i]);
}
// On returning to Normal:
normal_start = i;
// At end of input (still in Normal):
template.push_str(&query[normal_start..len]);
```

This batches contiguous Normal-state runs into a single `push_str` call. For a typical query like `SELECT * FROM player WHERE game_id = 42`, the `SELECT * FROM player WHERE game_id = ` prefix is flushed in one call instead of 38 individual `push` calls.

The [Rust `String::push_str` implementation](https://doc.rust-lang.org/src/alloc/string.rs.html) copies bytes with `memcpy`, which is significantly faster than repeated `push` calls that each check capacity and potentially reallocate.

### IN-list regex skip

Most SQL queries do not contain `IN (...)` clauses. The tokenizer tracks whether the `IN` keyword appears:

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

If `has_in_list` is false after the main loop, the regex post-pass (`IN_LIST_RE.replace_all`) is skipped entirely. Queries with no IN clause never run the regex.

### `Cow::Borrowed` optimization

When the regex does run but makes no replacements (e.g., `IN (?)` is already collapsed), `Regex::replace_all` returns `Cow::Borrowed`. The code checks for this:

```rust
let template = if has_in_list {
    match IN_LIST_RE.replace_all(&template, "IN (?)") {
        Cow::Borrowed(_) => template,    // no allocation
        Cow::Owned(s) => s,              // one allocation
    }
} else {
    template                              // no regex at all
};
```

### `LazyLock` for regex

The `IN_LIST_RE` regex is compiled once via [`std::sync::LazyLock`](https://doc.rust-lang.org/std/sync/struct.LazyLock.html) (stable since Rust 1.80):

```rust
static IN_LIST_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)IN\s*\(\s*\?(?:\s*,\s*\?)*\s*\)").unwrap()
});
```

`LazyLock` is preferred over the `lazy_static!` macro because it is in `std`, no external dependency needed.

### Other micro-optimizations

- **`String::with_capacity(query.len())`**: pre-allocates the template to avoid reallocation in the common case where the template is slightly shorter than the input.
- **`std::mem::take(&mut current_value)`**: moves the accumulated literal value into `params` without cloning, replacing `current_value` with an empty `String` in place. This is a zero-cost ownership transfer.
- **`is_identifier_byte_before()`**: checks whether the byte before a digit is alphanumeric or underscore, preventing digits within identifiers (`player2`, `col_1`) from being misinterpreted as numeric literals.

## HTTP normalizer

### Hand-coded UUID check

The HTTP normalizer replaces UUID path segments with `{uuid}`. Instead of using a regex, the check is hand-coded:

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

**Why hand-coded?** This function is called on every path segment of every HTTP URL in the pipeline. A compiled regex (`Regex::is_match`) runs the regex engine on every call. The hand-coded check is a length check (fast rejection for >99% of segments), four byte comparisons for dash positions and a single pass for hex digits.

### Identifier-like segments

Besides numeric segments and dashed UUIDs, two shapes become `{id}`, because they otherwise gave one template per value:

- A hex string of at least 16 characters with a digit, in any case: a dashless UUID, a Mongo `ObjectId`, a SHA digest. No path word that long uses only the letters `a` to `f`.
- An upper-case alphanumeric code of at least 4 characters, such as a dossier number (`K7QX2P`) or an invoice number (`INV2024001`). Letters and digits must alternate at least twice, or the digits must run 6 long. Fixed words built from a prefix and a short number (`UTF8`, `H264`, `X509`, `SHA256`, `ISO8601`, `ED25519`) stay, and so do lower-case path words (`v2`, `oauth2`) and all-letter segments (`CSV`). The cost: an id whose letters and digits sit in two blocks (`ORD12345`, `QWERT7`) stays as is, and a fixed word that alternates twice (`AES256GCM`, `UTF16LE`, `I18N`) becomes `{id}`. Fixed words in URL paths are lower case far more often, and those are never codes.

Neither rule has an upper bound on length, like a numeric segment. The code rule is off for RPC targets (`service/method`, recognized by having no leading slash, no `scheme://` and no `host:port`): an IDL name such as `WAFV2` is never a per-call value. Lower-case and mixed-case identifiers that are not hex are not covered: telling them from path words takes more than a byte check.

`source.endpoint` gets the same masking where OTLP, Jaeger or Zipkin ingestion falls back to a URL attribute (`url.path`, `http.target`, `http.url`, `url.full`) for want of `http.route`: `/dossiers/K7QX2P` and `/dossiers/R4TN8W` then share one ack signature. Only that fallback masks. An `http.route` template is authoritative, and masking it would fold `/rest/api/2/issue/{key}` and `/rest/api/3/issue/{key}` into one endpoint, so that acknowledging one would silence the other. A consumer destination and the `source.endpoint` of a native-format input are kept for the same reason. `diff` compares the findings and endpoints it left unmatched once more in their masked form, so a baseline written before the masking still compares cleanly, without folding the numbered routes that matched exactly.

### `split_origin` and host-aware grouping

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

This splits the authority from the path without pulling in the [url](https://docs.rs/url/) crate (~50KB binary overhead). It handles `http://`, `https://` and bare paths (`/api/foo`, which have no authority).

The callee host is then kept in the template for DNS-addressed calls (`GET user-svc/api/foo`) and dropped for IP-literal authorities. `host_group_prefix` classifies the authority. An IPv4 dotted-decimal or a bracketed IPv6 literal is a load-balanced replica address and is dropped, so pods behind one service keep deduping into one template. A DNS hostname is lowercased, stripped of RFC 3986 userinfo and port, and prepended to the path.

Keeping the host stops two calls to the same path on different backends (`http://ms-a/x`, `http://ms-b/x`) from collapsing into one template and raising a false `redundant_http`. Because the finding signature hashes the template (`acknowledgments::compute_signature`), an outbound-HTTP finding's ack signature depends on the callee host.

### Recorded URL templates

An HTTP event can carry the URL template its instrumentation recorded, `SpanEvent.url_template`: the OpenTelemetry `url.template` attribute, else the Micrometer Observation `uri` tag of a client span (see [OTLP conversion](./06-INGESTION-AND-DAEMON.md#otlp-conversion)). The path masking only recognizes identifier shapes, so `/users/alice` and `/users/bob` give two templates, and an N+1 loop over names never forms a group. The recorded template names the variable instead.

`normalize_http_with_template` takes the shape of the path from the template, and the host and params from the raw URL, which stays the event's `target`:

- The host is kept or dropped as `host_group_prefix` decides for the raw URL, so two services exposing one path stay apart.
- The template loses its query part, and its segments are aligned with the trailing segments of the raw path. Micrometer records the string given to `.uri(...)` without the client's `baseUrl`, so `http://svc/api/v1` plus `/users/{id}` gives a raw path longer than the template. The leading extra segments stay in front of the template, masked.
- A segment holding `{`, or a `:name` segment in the Express style the `url.template` semconv examples also show, is a variable: it stays as written and the raw segment becomes a param. A literal segment must equal its raw segment once both are masked, which also lets a template built by string concatenation (`/users/42`) match `/users/43`.
- Params are the raw query params, then each raw segment aligned with a variable or masked, in path order. The N+1 rule counts them, which is why the template does not replace `target`.

A template that is not a path, holds whitespace, has more segments than the raw path, or has a literal that differs from the URL does not describe this call, and the event falls back to `normalize_http`. An event without a template is normalized as before, so the templates and signatures of OpenTelemetry agent spans do not move. Findings of a service whose spans carry a template change signature once, since the signature hashes the template. The output is a fixed point of `remask_http_template`, the remask applied to older reports: literal and prefix segments are already masked, and a `{variable}` or `:variable` is no identifier shape.

### Query parameter limit

Query parameters are stripped from the URL template and collected into `params`. The collection is capped at 100 parameters via `.take(100)` to prevent unbounded memory allocation from URLs with adversarially large query strings. Since query parameters are not part of the normalized template, excess parameters beyond 100 are not extracted.

### Pre-allocation

```rust
let mut result = String::with_capacity(path.len() + 8);
```

The `+ 8` accounts for the longest replacement (`{uuid}` = 6 chars, replacing a 36-char UUID). This avoids reallocation in the common case where replacements make the path shorter.

## Normalization dispatcher

The `normalize()` function dispatches on `event_type`:

```rust
pub fn normalize(event: SpanEvent) -> NormalizedEvent {
    match event.event_type {
        EventType::Sql => { /* sql::normalize_sql(...) */ }
        EventType::HttpOut => { /* http::normalize_http_with_template(...), else http::normalize_http(...) */ }
        EventType::Messaging => { /* "{operation} {target}", no params */ }
    }
}
```

The messaging arm normalizes nothing: a topic or queue name is already a
template, with no variable part to extract. Routing it through
`normalize_http` would mask numeric segments as `{id}` and strip the account
id out of an SQS queue ARN, merging two AWS accounts into one template. The
one transformation it does apply lives in `sanitize_span_event`, not here. A
destination carrying a scheme (`amqp://user:pass@host/q`) has its userinfo
and query stripped, because unlike SQL and HTTP this arm has no parser
between an operator-supplied string and the finding template. A scheme-less
destination is left byte-for-byte alone, since `@` and `#` are legal in
queue names (`ORDERS@QM1`, `logs.#`) and rewriting them would merge distinct
destinations.

`normalize_all()` is a simple `events.into_iter().map(normalize).collect()`. The `into_iter()` consumes the input vector and each `SpanEvent` is moved (not cloned) into the normalizer.

## Defense-in-depth

**Query truncation.** `normalize_sql` truncates input at `MAX_QUERY_LEN` (64 KB) before processing to prevent the state-machine tokenizer from running on adversarially large inputs. Truncation uses `floor_char_boundary` to avoid splitting multi-byte UTF-8 characters. This is a second layer after the `sanitize_span_event` field caps applied at the ingestion boundary.
