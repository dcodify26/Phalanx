//! Phase 0 proptest baseline for `phalanx-mql4-gen`.
//!
//! This file exists to prove proptest is wired into the workspace and into
//! `cargo nextest`'s ci profile from day one. Phase 3 will replace the
//! placeholder with the real generator invariants:
//!   - Every rendered template parses as valid MQL4 (round-trips through
//!     the look-ahead lint binary at zero violations).
//!   - Variable substitution never produces a forbidden lookahead token
//!     (`Close[0]`, `Bid`, `Ask`, etc.) in the signal-evaluation block.
//!   - Methodology YAML → `.mq4` rendering is deterministic for a given
//!     methodology (byte-identical output across runs).
//!
//! Reference: 00-RESEARCH.md §6.2 + §1 (look-ahead lint context).

use proptest::prelude::*;

proptest! {
    #[test]
    fn placeholder_until_phase_3(seed in 0u64..1000) {
        prop_assert!(seed < u64::MAX);
    }
}
