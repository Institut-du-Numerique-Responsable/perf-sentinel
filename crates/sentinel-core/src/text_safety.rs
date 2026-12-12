//! Pure helpers used by every text renderer that prints attacker-controlled
//! strings to a terminal: ANSI/OSC 8 stripping, BiDi/invisible-format
//! filtering and HTTPS URL gating.

use std::borrow::Cow;
use std::fmt::Write as _;

/// True for the control ranges that a terminal can act on: C0 (`0x00..0x20`),
/// DEL (`0x7f`), and C1 (`0x80..=0x9F`). The C1 set includes the single-byte
/// CSI (`U+009B`), ST (`U+009C`) and OSC (`U+009D`) introducers honoured by
/// xterm and other VT-family terminals when 8-bit controls are enabled.
fn is_dangerous_control(c: char) -> bool {
    let code = c as u32;
    code < 0x20 || code == 0x7f || (0x80..=0x9F).contains(&code)
}

/// Return true for Unicode `BiDi` override and invisible format characters
/// that can confuse text renderers (Trojan Source class of attack,
/// CVE-2021-42574).
pub(crate) fn is_bidi_or_invisible(c: char) -> bool {
    matches!(
        c,
        '\u{00AD}' // Soft hyphen (visually invisible mid-word)
        | '\u{061C}' // Arabic Letter Mark (BiDi formatting)
        | '\u{180E}' // Mongolian Vowel Separator (deprecated invisible)
        | '\u{202A}'..='\u{202E}' // LRE, RLE, PDF, LRO, RLO
        | '\u{2060}'..='\u{2064}' // Word Joiner + invisible operators
        | '\u{2066}'..='\u{2069}' // LRI, RLI, FSI, PDI
        | '\u{200B}'..='\u{200F}' // ZWSP, ZWNJ, ZWJ, LRM, RLM
        | '\u{FEFF}' // BOM / zero-width no-break space
    )
}

/// Drop Unicode `BiDi`-override and invisible-format characters from a
/// free-text string before emitting it. Signature construction
/// (`acknowledgments::push_signature_head`) filters the same set char by
/// char, so canonical signatures cannot carry trojan characters that would
/// spoof ack matching.
///
/// Probe-before-allocate: real-world inputs (service names, endpoints)
/// are clean, so the common case returns `Cow::Borrowed` zero-copy.
pub(crate) fn strip_bidi_and_invisible(s: &str) -> Cow<'_, str> {
    if s.chars().any(is_bidi_or_invisible) {
        Cow::Owned(s.chars().filter(|c| !is_bidi_or_invisible(*c)).collect())
    } else {
        Cow::Borrowed(s)
    }
}

/// Replace control characters with `?` and drop `BiDi`/invisible format
/// characters, so an attacker-controlled string in a JSON `Report` cannot
/// inject ANSI escape sequences, OSC 8 hyperlinks, cursor controls,
/// Trojan Source reordering or other terminal payloads. Covers C0, DEL
/// and C1 ranges (see [`is_dangerous_control`]) plus the
/// [`is_bidi_or_invisible`] set.
#[must_use]
pub fn sanitize_for_terminal(input: &str) -> Cow<'_, str> {
    let stripped = strip_bidi_and_invisible(input);
    if !stripped.chars().any(is_dangerous_control) {
        return stripped;
    }
    let cleaned: String = stripped
        .chars()
        .map(|c| if is_dangerous_control(c) { '?' } else { c })
        .collect();
    Cow::Owned(cleaned)
}

/// Re-encode as `\uXXXX` the characters of serialized JSON that a terminal
/// acts on and `serde_json` leaves raw: DEL, C1 and the `BiDi`/invisible
/// set. The JSON value is unchanged, since none of them is structural, so
/// the output stays exact for a pipe and harmless on a terminal. Valid
/// JSON holds C0 only as whitespace between tokens, never raw inside a
/// string: a lone carriage return there, which would move the cursor back
/// over the line, becomes a space, the same value. A CRLF line ending stays.
#[must_use]
pub fn escape_json_for_terminal(json: &str) -> Cow<'_, str> {
    let unsafe_char =
        |c: char| (c >= '\u{7f}' && is_dangerous_control(c)) || is_bidi_or_invisible(c);
    // A CR not followed by LF sends the cursor back over the line; a CRLF
    // line ending only ends the line.
    let lone_cr = |rest: &str| rest.starts_with('\r') && !rest.starts_with("\r\n");
    if !json.chars().any(unsafe_char)
        && !json.match_indices('\r').any(|(at, _)| lone_cr(&json[at..]))
    {
        return Cow::Borrowed(json);
    }
    let mut out = String::with_capacity(json.len() + 16);
    for (at, c) in json.char_indices() {
        if lone_cr(&json[at..]) {
            out.push(' ');
        } else if unsafe_char(c) {
            let mut units = [0u16; 2];
            for unit in c.encode_utf16(&mut units) {
                let _ = write!(out, "\\u{unit:04x}");
            }
        } else {
            out.push(c);
        }
    }
    Cow::Owned(out)
}

/// Strip markdown inline-code backticks from a recommendation string for
/// plain-text sinks (terminal, SARIF). The HTML report keeps the backticks
/// and renders the delimited tokens as code chips. Everywhere else they
/// are noise. Returns the input untouched when it carries no backticks.
#[must_use]
pub fn strip_code_ticks(input: &str) -> Cow<'_, str> {
    if input.contains('`') {
        Cow::Owned(input.replace('`', ""))
    } else {
        Cow::Borrowed(input)
    }
}

/// Return the URL only when it is HTTPS and free of control chars.
/// Defends against schema spoofing and OSC 8 hyperlink injection from
/// `suggested_fix.reference_url` values planted in a deserialized report.
#[must_use]
pub fn safe_url(url: &str) -> Option<&str> {
    if url.starts_with("https://")
        && !url
            .chars()
            .any(|c| is_dangerous_control(c) || is_bidi_or_invisible(c))
    {
        Some(url)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safe_url_refuses_bidi_and_invisible_characters() {
        assert_eq!(
            safe_url("https://example.com/fix"),
            Some("https://example.com/fix")
        );
        assert_eq!(safe_url("https://example.com/\u{202E}gpj.exe"), None);
        assert_eq!(safe_url("https://exa\u{200B}mple.com/"), None);
    }

    #[test]
    fn escape_json_for_terminal_keeps_the_value_and_drops_raw_controls() {
        let value = serde_json::json!({"service": "a\u{9b}31mb\u{202E}c\u{7f}", "n": 1});
        let pretty = serde_json::to_string_pretty(&value).unwrap();
        let escaped = escape_json_for_terminal(&pretty);
        assert!(
            !escaped
                .chars()
                .any(|c| c == '\u{9b}' || c == '\u{202E}' || c == '\u{7f}')
        );
        assert!(escaped.contains('\n'), "structural newlines stay");
        let back: serde_json::Value = serde_json::from_str(&escaped).unwrap();
        assert_eq!(back, value);
        assert!(matches!(
            escape_json_for_terminal("{\"a\": 1}"),
            Cow::Borrowed(_)
        ));
        // A raw carriage return can only be whitespace between tokens.
        let hub = "{\"a\": 1,\r\"b\": 2}";
        let escaped = escape_json_for_terminal(hub);
        assert!(!escaped.contains('\r'));
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&escaped).unwrap(),
            serde_json::from_str::<serde_json::Value>(hub).unwrap()
        );
        // A CRLF line ending only ends the line: kept byte for byte.
        let crlf = "{\r\n  \"a\": 1\r\n}";
        assert!(matches!(escape_json_for_terminal(crlf), Cow::Borrowed(_)));
    }

    #[test]
    fn sanitize_borrows_clean_input() {
        match sanitize_for_terminal("clean ascii") {
            Cow::Borrowed(s) => assert_eq!(s, "clean ascii"),
            Cow::Owned(_) => panic!("clean input should not allocate"),
        }
    }

    #[test]
    fn sanitize_replaces_all_control_chars() {
        let dirty = "a\x1bb\x07c\x00d\x7fe\nf";
        let cleaned = sanitize_for_terminal(dirty);
        assert_eq!(cleaned.as_ref(), "a?b?c?d?e?f");
    }

    #[test]
    fn sanitize_replaces_c1_control_range() {
        // U+0080..=U+009F encodes as `0xC2 0x80..0x9F` in UTF-8 and passes
        // a byte-level filter that only checks `< 0x20`. xterm with 8-bit
        // controls enabled honours U+009B (CSI), U+009C (ST), U+009D (OSC).
        let dirty = "a\u{009b}[31mb\u{009d}OSC\u{009c}c";
        let cleaned = sanitize_for_terminal(dirty);
        assert_eq!(cleaned.as_ref(), "a?[31mb?OSC?c");
    }

    #[test]
    fn sanitize_strips_bidi_and_invisible_chars() {
        // Trojan Source class: RLO and ZWSP must not reach the terminal.
        let dirty = "user\u{202E}nimda\u{200B}x";
        assert_eq!(sanitize_for_terminal(dirty).as_ref(), "usernimdax");
    }

    #[test]
    fn sanitize_strips_bidi_and_replaces_controls_together() {
        let dirty = "a\u{202E}\x1bb";
        assert_eq!(sanitize_for_terminal(dirty).as_ref(), "a?b");
    }

    #[test]
    fn safe_url_rejects_c1_control_chars() {
        assert_eq!(safe_url("https://a.com/\u{009b}[0m"), None);
    }

    #[test]
    fn safe_url_accepts_clean_https() {
        assert_eq!(
            safe_url("https://example.com/x"),
            Some("https://example.com/x")
        );
    }

    #[test]
    fn safe_url_rejects_non_https_and_control_chars() {
        assert_eq!(safe_url("http://example.com"), None);
        assert_eq!(safe_url("javascript:alert(1)"), None);
        assert_eq!(safe_url("ftp://example.com"), None);
        assert_eq!(safe_url("https://a.com/\x1b[0m"), None);
        assert_eq!(safe_url(""), None);
    }
}
