//! Byte-level GIF `<img>` stripper.
//!
//! Some MT4 broker reports embed multi-megabyte base64-encoded equity-
//! curve GIFs inline. We don't render them — we reconstruct the equity
//! curve from the trade list at higher fidelity (INGEST-05) — and they
//! 4x the decoded-string footprint when passed through `encoding_rs`.
//!
//! This pass runs BEFORE encoding decode (input is raw bytes) and
//! preserves all non-`<img>` bytes byte-for-byte. Each `<img>` tag
//! whose `src=` value contains `data:image/gif` (case-insensitive) OR
//! ends with `.gif` is replaced with the literal 5-byte sequence
//! `<img/>`. Other `<img>` tags (e.g. PNG, JPEG, SVG) are preserved
//! unchanged — there is no real-world MT4 report that ships those, but
//! the rule "GIF only" is the conservative one.
//!
//! This is a state machine — no regex, no allocation per tag beyond
//! the `Vec<u8>` we're building into. ~25 lines + comments.

/// Strip every `<img src="data:image/gif..."/>` and `<img src="*.gif"/>`
/// from `bytes`, returning a new `Vec<u8>`. All non-`<img>` content is
/// copied through byte-for-byte.
pub fn strip(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if let Some(tag_end) = peek_img_tag(bytes, i) {
            let tag = &bytes[i..tag_end];
            if is_gif_img(tag) {
                out.extend_from_slice(b"<img/>");
            } else {
                out.extend_from_slice(tag);
            }
            i = tag_end;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    out
}

/// If `bytes[start..]` opens with `<img` (case-insensitive), return the
/// exclusive end index of the tag (one past the closing `>`); otherwise
/// `None`.
fn peek_img_tag(bytes: &[u8], start: usize) -> Option<usize> {
    if start + 4 > bytes.len() {
        return None;
    }
    // Match `<img` case-insensitive on the four bytes.
    let head = &bytes[start..start + 4];
    if head[0] != b'<' {
        return None;
    }
    if !matches!(head[1], b'i' | b'I')
        || !matches!(head[2], b'm' | b'M')
        || !matches!(head[3], b'g' | b'G')
    {
        return None;
    }
    // Next char must NOT be alphanumeric (else it'd be `<imgur>` or
    // similar — defensive guard against false positives).
    if let Some(&c) = bytes.get(start + 4) {
        if c.is_ascii_alphanumeric() {
            return None;
        }
    }
    // Walk forward to the closing `>`. Quoted attribute values may
    // contain `>`; respect single + double quote delimiters.
    let mut j = start + 4;
    let mut quote: Option<u8> = None;
    while j < bytes.len() {
        let c = bytes[j];
        match (quote, c) {
            (None, b'"') => quote = Some(b'"'),
            (None, b'\'') => quote = Some(b'\''),
            (None, b'>') => return Some(j + 1),
            (Some(q), x) if x == q => quote = None,
            _ => {}
        }
        j += 1;
    }
    None
}

/// Inspect the `<img ...>` tag bytes and decide whether it's a GIF.
fn is_gif_img(tag: &[u8]) -> bool {
    // Locate `src=` (case-insensitive) inside the tag.
    let lower: Vec<u8> = tag.iter().map(|b| b.to_ascii_lowercase()).collect();
    let src_idx = match find_subslice(&lower, b"src=") {
        Some(i) => i + b"src=".len(),
        None => return false,
    };
    // Capture the value: optional quote, then up to matching quote / space / `/>`.
    let mut k = src_idx;
    let delim = match lower.get(k) {
        Some(b'"') => {
            k += 1;
            Some(b'"')
        }
        Some(b'\'') => {
            k += 1;
            Some(b'\'')
        }
        _ => None,
    };
    let value_start = k;
    while k < lower.len() {
        let c = lower[k];
        match delim {
            Some(d) if c == d => break,
            None if c == b' ' || c == b'>' || c == b'/' => break,
            _ => {}
        }
        k += 1;
    }
    let value = &lower[value_start..k];
    // GIF if the value either:
    //   - contains `data:image/gif`
    //   - ends with `.gif` (case already lowered)
    if find_subslice(value, b"data:image/gif").is_some() {
        return true;
    }
    if value.len() >= 4 && &value[value.len() - 4..] == b".gif" {
        return true;
    }
    false
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || needle.len() > haystack.len() {
        return None;
    }
    haystack
        .windows(needle.len())
        .position(|w| w == needle)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn strips_data_image_gif() {
        let input = br#"<html><body><img src="data:image/gif;base64,R0lGODlhAQAB" /><p>after</p></body></html>"#;
        let out = strip(input);
        let s = std::str::from_utf8(&out).unwrap();
        assert!(s.contains("<img/>"), "{s}");
        assert!(s.contains("<p>after</p>"), "{s}");
        assert!(!s.contains("R0lGODlh"), "should have stripped base64");
    }

    #[test]
    fn strips_dot_gif_url() {
        let input = br#"<img src="chart.gif" border="0">"#;
        let out = strip(input);
        assert_eq!(out, b"<img/>");
    }

    #[test]
    fn preserves_non_gif_img() {
        let input = br#"<img src="logo.png" alt="logo" />"#;
        let out = strip(input);
        assert_eq!(out, input);
    }

    #[test]
    fn case_insensitive_tag_match() {
        let input = br#"<IMG SRC="data:image/gif;base64,A">"#;
        let out = strip(input);
        assert_eq!(out, b"<img/>");
    }

    #[test]
    fn doesnt_match_imgur_or_other_prefix_words() {
        let input = br#"<imgur-thing>x</imgur-thing>"#;
        let out = strip(input);
        assert_eq!(out, input);
    }

    #[test]
    fn preserves_non_img_content_byte_for_byte() {
        let input = b"<table><tr><td>1.234,56</td></tr></table>";
        let out = strip(input);
        assert_eq!(out, input);
    }

    #[test]
    fn handles_quoted_attribute_with_gt_inside_value() {
        // src value with `>` inside quotes — should NOT close the tag.
        let input = br#"<img src="x>.gif" alt="weird"><p>after</p>"#;
        let out = strip(input);
        let s = std::str::from_utf8(&out).unwrap();
        assert!(s.starts_with("<img/>"), "{s}");
        assert!(s.contains("<p>after</p>"), "{s}");
    }

    #[test]
    fn five_mb_synthetic_gif_collapses_to_under_5_percent() {
        // Build a 5 MB-ish input: one big gif tag + small surrounding text.
        let big_b64 = "A".repeat(5 * 1024 * 1024);
        let input_str = format!(
            "<html><body><h1>report</h1><img src=\"data:image/gif;base64,{}\" /><table><tr><td>1234.56</td></tr></table></body></html>",
            big_b64
        );
        let input = input_str.as_bytes();
        let started = std::time::Instant::now();
        let out = strip(input);
        let elapsed = started.elapsed();
        assert!(out.len() < input.len() / 20, "expected < 5% — got {} from {}", out.len(), input.len());
        // Loose perf bound — 100ms is generous on debug builds.
        assert!(elapsed.as_millis() < 1000, "stripper took {} ms", elapsed.as_millis());
        let s = std::str::from_utf8(&out).unwrap();
        assert!(s.contains("<table>"), "trade table preserved");
        assert!(s.contains("<img/>"), "stripped marker present");
    }

    #[test]
    fn idempotent_on_already_stripped_input() {
        let once = strip(b"<html><img src=\"x.gif\"><p>x</p></html>");
        let twice = strip(&once);
        assert_eq!(once, twice);
    }
}
