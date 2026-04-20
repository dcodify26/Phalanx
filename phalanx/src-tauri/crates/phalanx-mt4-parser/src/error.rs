//! Stage-tagged parser errors.
//!
//! Every variant carries enough context for an actionable user-facing
//! message. The host `services::ingest` layer will wrap these in
//! `AppError::Parser(ParserError)` and the frontend will surface them
//! verbatim — which is why each variant's `Display` is human-readable.

use phalanx_domain::Locale;
use std::path::{Path, PathBuf};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ParserError {
    #[error("encoding detection failed: {reason}")]
    EncodingDetect { reason: String },

    #[error("locale detection failed (sample too small or all-text)")]
    LocaleDetect,

    #[error("header parse failed at field '{field}': {reason}")]
    HeaderParse { field: String, reason: String },

    #[error("trade row {row} parse failed: {reason}")]
    TradeRowParse { row: u32, reason: String },

    #[error(
        "trade-count mismatch: header reports {expected_from_header}, parsed \
         {parsed_round_trips} round-trips ({unmatched_open_orders} open at end)"
    )]
    TradeCountMismatch {
        expected_from_header: u32,
        parsed_round_trips: u32,
        unmatched_open_orders: u32,
    },

    #[error("decimal parse failed for value '{value}' under locale {locale:?}: {message}")]
    DecimalParse {
        value: String,
        locale: Locale,
        // Field renamed from `source` because thiserror auto-treats a
        // field literally named `source` as the source-error chain
        // (requiring `std::error::Error`). We just want the inner
        // message.
        message: String,
    },

    #[error("optimization-report extraction failed: {reason}")]
    OptimizationParse { reason: String },

    #[error("suspicious report: {reason}")]
    Suspicious { reason: String },

    #[error("io error reading {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}

impl ParserError {
    /// Hook for the host's service layer to attach a file path to a
    /// path-less parser error (e.g. wrap a `DecimalParse` with the
    /// fixture path so the user sees both).
    ///
    /// Phase 1 is a no-op — the variants that need a path already
    /// carry one (`Io`). Reserved for Plan 03 when the ingest service
    /// may want richer context.
    pub fn with_path(self, _path: &Path) -> Self {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trade_count_mismatch_message_includes_counts() {
        let err = ParserError::TradeCountMismatch {
            expected_from_header: 200,
            parsed_round_trips: 198,
            unmatched_open_orders: 1,
        };
        let msg = err.to_string();
        assert!(msg.contains("200"), "{msg}");
        assert!(msg.contains("198"), "{msg}");
        assert!(msg.contains("1"), "{msg}");
        assert!(msg.contains("open"), "{msg}");
    }

    #[test]
    fn encoding_detect_message_starts_with_stage_name() {
        let err = ParserError::EncodingDetect {
            reason: "no recognised charset".into(),
        };
        assert!(err.to_string().starts_with("encoding detection failed"));
    }

    #[test]
    fn decimal_parse_message_carries_value_and_locale() {
        let err = ParserError::DecimalParse {
            value: "abc".into(),
            locale: Locale::Comma,
            message: "invalid digit".into(),
        };
        let msg = err.to_string();
        assert!(msg.contains("abc"), "{msg}");
        assert!(msg.contains("Comma"), "{msg}");
    }

    #[test]
    fn with_path_is_noop_in_phase_1() {
        let err = ParserError::LocaleDetect;
        let same = err.with_path(Path::new("ignored.htm"));
        assert!(matches!(same, ParserError::LocaleDetect));
    }
}
