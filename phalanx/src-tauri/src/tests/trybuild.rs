//! COMPL-03 — trybuild harness for compile-fail proofs.
//!
//! Each fixture under `tests/compile_fail/` is asserted to NOT compile.
//! If any fixture starts compiling successfully, the test fails — which
//! is the load-bearing safety check for COMPL-03 (compile-time absent
//! demo-only enforcement).
//!
//! See `.planning/phases/00-foundation-compliance-gates/00-RESEARCH.md`
//! §5.2 for the doctrine; see each fixture's module docs for the
//! specific invariant it pins.
//!
//! CI invocation (extended in `.github/workflows/ci.yml` by Plan 00-04):
//!
//! ```bash
//! cargo test --manifest-path src-tauri/Cargo.toml --test trybuild
//! ```

#[test]
fn no_live_account_kind_compiles_fail() {
    let t = trybuild::TestCases::new();
    // The fixture tries to construct `phalanx_domain::AccountKind::Live`
    // and MUST fail to compile. trybuild asserts non-zero compiler exit
    // (we deliberately do NOT pin a `.stderr` file because the exact
    // wording can shift with rustc version bumps; "doesn't compile" is
    // the only invariant that matters for COMPL-03).
    t.compile_fail("tests/compile_fail/no_live_kind.rs");
}
