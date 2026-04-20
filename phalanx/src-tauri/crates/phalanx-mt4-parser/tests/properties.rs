//! Property tests for parser invariants.
//!
//! Default 256 cases per `proptest!` block. Cases are seeded
//! deterministically so failures are reproducible across machines.

use phalanx_mt4_parser::{encoding, gif_strip, locale};
use phalanx_mt4_parser::Locale;
use proptest::prelude::*;
use rust_decimal::Decimal;

proptest! {
    /// For any Decimal in [-1e9, 1e9] with up to 2 decimal places,
    /// formatting under either locale + parsing back returns the
    /// original value. Catches off-by-one separator handling +
    /// encoding-side rounding.
    #[test]
    fn locale_round_trip_dot(
        value in -1_000_000_000i64..1_000_000_000i64,
        frac in 0u32..100u32,
    ) {
        let mantissa = value.checked_mul(100).expect("overflow guarded by range");
        let mantissa = mantissa.checked_add(frac as i64).expect("overflow guarded by range");
        let dec = Decimal::new(mantissa, 2);
        let formatted = locale::format_under_locale(dec, Locale::Dot);
        let parsed = locale::parse_decimal(&formatted, Locale::Dot)
            .expect("valid format must parse");
        prop_assert_eq!(parsed, dec);
    }

    #[test]
    fn locale_round_trip_comma(
        value in -1_000_000_000i64..1_000_000_000i64,
        frac in 0u32..100u32,
    ) {
        let mantissa = value.checked_mul(100).expect("overflow guarded");
        let mantissa = mantissa.checked_add(frac as i64).expect("overflow guarded");
        let dec = Decimal::new(mantissa, 2);
        let formatted = locale::format_under_locale(dec, Locale::Comma);
        let parsed = locale::parse_decimal(&formatted, Locale::Comma)
            .expect("valid format must parse");
        prop_assert_eq!(parsed, dec);
    }

    /// gif_strip is idempotent — strip(strip(bytes)) == strip(bytes).
    /// Catches over-eager stripping that would compound on re-runs.
    #[test]
    fn gif_strip_idempotent(bytes in proptest::collection::vec(any::<u8>(), 0..10000)) {
        let once = gif_strip::strip(&bytes);
        let twice = gif_strip::strip(&once);
        prop_assert_eq!(once, twice);
    }

    /// encoding::decode is idempotent on its own UTF-8 output for the
    /// supported encodings. Decoding a UTF-8 string and decoding the
    /// resulting bytes must yield the same string.
    #[test]
    fn encoding_decode_idempotent_on_utf8_text(
        s in "[\\x00-\\x7F]{0,200}",
    ) {
        // ASCII subset — guaranteed UTF-8 + Windows-1252 compatible.
        let (once_text, _) = encoding::decode(s.as_bytes()).expect("ascii decodes");
        let (twice_text, _) = encoding::decode(once_text.as_bytes()).expect("ascii decodes");
        prop_assert_eq!(once_text, twice_text);
    }

    /// Locale detection on a synthesised numeric-cell-only DOM is
    /// deterministic: feed N comma-decimal numbers + N dot-decimal
    /// numbers and assert the majority wins.
    #[test]
    fn locale_detect_majority_voting(
        n_comma in 6u32..30u32,
        n_dot in 0u32..5u32,
    ) {
        let mut html = String::from("<html><body><table>");
        for i in 0..n_comma {
            html.push_str(&format!("<tr><td>{}123,45</td></tr>", i));
        }
        for i in 0..n_dot {
            html.push_str(&format!("<tr><td>{}123.45</td></tr>", i));
        }
        html.push_str("</table></body></html>");
        let dom = scraper::Html::parse_document(&html);
        let detected = locale::detect(&dom).expect("detect");
        prop_assert_eq!(detected, Locale::Comma);
    }
}
