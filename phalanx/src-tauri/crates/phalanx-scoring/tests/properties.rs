//! Phase 0 proptest baseline for `phalanx-scoring`.
//!
//! This file exists to prove proptest is wired into the workspace and into
//! `cargo nextest`'s ci profile from day one. Phase 2 will replace the
//! placeholder with the real composite-score invariants:
//!   - Score is monotonic in the smoothness term (R² of the equity curve).
//!   - Score never increases when drawdown / chop / OOS-degradation
//!     penalties grow (anti-overfitting invariant).
//!   - Score is invariant under units-only rescales of the input series.
//!
//! Reference: 00-RESEARCH.md §6.2.

use proptest::prelude::*;

proptest! {
    #[test]
    fn placeholder_until_phase_2(seed in 0u64..1000) {
        prop_assert!(seed < u64::MAX);
    }
}
