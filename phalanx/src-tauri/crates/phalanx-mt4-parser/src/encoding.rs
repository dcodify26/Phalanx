//! Encoding detection + decode (INGEST-02).
//!
//! Three steps in priority order:
//!   1. UTF-8 BOM check (cheap; rare in MT4 output but safe to test).
//!   2. `<meta charset="...">` hint extracted from the first 1024 bytes
//!      via a Windows-1252 lossless decode (ASCII-safe for the hint).
//!   3. UTF-8 strict; fall through to Windows-1252 (which has no
//!      "invalid byte" pattern — every byte maps somewhere — so it
//!      always succeeds and is the safe MT4-on-Windows default).
//!
//! Per RESEARCH §"Encoding detection". MT4 reports come in three known
//! flavours: UTF-8 (rare modern builds), Windows-1252 (US/UK/EU
//! Latin), Windows-1251 (RU brokers — Cyrillic). The meta-charset hint
//! is the most reliable signal when present.

use crate::error::ParserError;
use encoding_rs::{Encoding, UTF_8, WINDOWS_1252};

/// Decode `bytes` to a `String` using the best detected encoding.
///
/// Returns the decoded string and the encoding that was used (so
/// downstream consumers — e.g. the `backtest_runs.encoding` column —
/// can record the provenance). On a fully ambiguous input falls back
/// to Windows-1252 because it accepts every byte; this matches MT4's
/// most common emission pattern on Windows.
pub fn decode(bytes: &[u8]) -> Result<(String, &'static Encoding), ParserError> {
    // Step 1: BOM check.
    if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        let (cow, _, had_errors) = UTF_8.decode(&bytes[3..]);
        if !had_errors {
            return Ok((cow.into_owned(), UTF_8));
        }
    }
    // Step 2: meta charset hint.
    let head_len = bytes.len().min(1024);
    let head = &bytes[..head_len];
    let (head_text, _, _) = WINDOWS_1252.decode(head);
    if let Some(charset) = extract_meta_charset(&head_text) {
        if let Some(enc) = Encoding::for_label(charset.as_bytes()) {
            let (cow, _, had_errors) = enc.decode(bytes);
            if !had_errors {
                return Ok((cow.into_owned(), enc));
            }
            // Hint claimed an encoding but decoding produced replacement
            // characters — fall through to sniff. Don't fail here; some
            // brokers ship Windows-1251 bodies under a generic
            // "iso-8859-1" hint and the strict UTF-8 step below will
            // flag the real winner.
            tracing::warn!(
                target: "phalanx_mt4_parser::encoding",
                "meta-charset hint '{}' produced replacement chars; falling through to sniff",
                charset
            );
        }
    }
    // Step 3a: UTF-8 strict.
    let (cow, _, had_errors) = UTF_8.decode(bytes);
    if !had_errors {
        return Ok((cow.into_owned(), UTF_8));
    }
    // Step 3b: Windows-1252 always succeeds (no invalid bytes).
    let (cow, _, _) = WINDOWS_1252.decode(bytes);
    Ok((cow.into_owned(), WINDOWS_1252))
}

/// Pull the value out of a `<meta http-equiv="Content-Type" content=
/// "text/html; charset=foo">` or `<meta charset="foo">` declaration in
/// the first 1KB of the document. Lower-case scan — the result is the
/// raw label (caller hands to `Encoding::for_label`).
fn extract_meta_charset(text: &str) -> Option<String> {
    let lower = text.to_ascii_lowercase();
    let idx = lower.find("charset=")?;
    let rest = &text[idx + "charset=".len()..];
    // Strip optional leading quote so the `find` below stops at the
    // CLOSING quote, not the opening one.
    let (rest, opening) = match rest.chars().next() {
        Some(q @ ('"' | '\'')) => (&rest[1..], Some(q)),
        _ => (rest, None),
    };
    let end = match opening {
        Some(q) => rest.find(q).unwrap_or(rest.len()),
        None => rest
            .find(|c: char| {
                c == ' '
                    || c == '>'
                    || c == ';'
                    || c == '/'
                    || c == '"'
                    || c == '\''
            })
            .unwrap_or(rest.len()),
    };
    let label = rest[..end].trim();
    if label.is_empty() {
        None
    } else {
        Some(label.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use encoding_rs::{WINDOWS_1251, WINDOWS_1252};
    use pretty_assertions::assert_eq;

    #[test]
    fn detects_utf8_bom() {
        let mut bytes = vec![0xEF, 0xBB, 0xBF];
        bytes.extend_from_slice("hello world".as_bytes());
        let (text, enc) = decode(&bytes).unwrap();
        assert_eq!(text, "hello world");
        assert_eq!(enc, UTF_8);
    }

    #[test]
    fn detects_meta_charset_windows_1251_with_cyrillic_body() {
        // Pre-encode a Cyrillic body in Windows-1251.
        let body_text = "<table><tr><td>Прибыль</td></tr></table>";
        let (encoded_body, _, had_errors) = WINDOWS_1251.encode(body_text);
        assert!(!had_errors);
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"<html><head><meta charset=\"windows-1251\"></head><body>");
        bytes.extend_from_slice(&encoded_body);
        bytes.extend_from_slice(b"</body></html>");

        let (text, enc) = decode(&bytes).unwrap();
        assert_eq!(enc, WINDOWS_1251, "should pick windows-1251 from meta hint");
        assert!(text.contains("Прибыль"), "Cyrillic should round-trip: {text}");
    }

    #[test]
    fn detects_http_equiv_content_type_charset_windows_1251() {
        let body_text = "Привет";
        let (encoded_body, _, _) = WINDOWS_1251.encode(body_text);
        let mut bytes = Vec::new();
        bytes.extend_from_slice(
            b"<html><head><meta http-equiv=\"Content-Type\" content=\"text/html; charset=windows-1251\"></head><body>",
        );
        bytes.extend_from_slice(&encoded_body);
        bytes.extend_from_slice(b"</body></html>");

        let (text, enc) = decode(&bytes).unwrap();
        assert_eq!(enc, WINDOWS_1251);
        assert!(text.contains("Привет"));
    }

    #[test]
    fn falls_through_to_windows_1252_when_no_bom_no_meta_with_extended_chars() {
        // Bytes 0x80..0xFF are valid in Windows-1252 but not strict UTF-8.
        // 0x80 is the Euro sign in 1252.
        let bytes = vec![b'p', b'r', b'i', b'c', b'e', b':', b' ', 0x80, b'1', b'0', b'0'];
        let (text, enc) = decode(&bytes).unwrap();
        assert_eq!(enc, WINDOWS_1252);
        assert!(text.contains("price:"));
        assert!(text.contains("\u{20AC}"), "Euro sign should decode: {text}");
    }

    #[test]
    fn plain_ascii_decodes_as_utf8() {
        let bytes = b"<html><body>plain ASCII</body></html>";
        let (text, enc) = decode(bytes).unwrap();
        assert_eq!(enc, UTF_8);
        assert_eq!(text, "<html><body>plain ASCII</body></html>");
    }

    #[test]
    fn extract_meta_charset_handles_quoted_value() {
        let text = "<meta charset=\"utf-8\">";
        assert_eq!(extract_meta_charset(text).as_deref(), Some("utf-8"));
    }

    #[test]
    fn extract_meta_charset_handles_http_equiv_form() {
        let text = "<meta http-equiv=\"Content-Type\" content=\"text/html; charset=windows-1252\">";
        assert_eq!(extract_meta_charset(text).as_deref(), Some("windows-1252"));
    }

    #[test]
    fn extract_meta_charset_returns_none_when_absent() {
        let text = "<meta name=\"author\" content=\"phalanx\">";
        assert_eq!(extract_meta_charset(text), None);
    }

    #[test]
    fn decode_idempotent_on_pure_ascii() {
        let bytes = b"<p>hello</p>";
        let (once, _) = decode(bytes).unwrap();
        let (twice, _) = decode(once.as_bytes()).unwrap();
        assert_eq!(once, twice);
    }
}
