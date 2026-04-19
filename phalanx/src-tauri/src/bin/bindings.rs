//! Standalone binary that regenerates the tauri-specta TypeScript bindings
//! without launching the Tauri app. Invoked by the `pnpm bindings` script
//! and by the CI pipeline before the build/test jobs so the diff is visible
//! in PRs (Pitfall B in 00-RESEARCH.md).

fn main() -> std::process::ExitCode {
    match phalanx_app_lib::export_bindings() {
        Ok(path) => {
            println!(
                "[bindings] regenerated {} from src-tauri/src/commands/",
                path.display()
            );
            std::process::ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("[bindings] FAILED: {e}");
            std::process::ExitCode::FAILURE
        }
    }
}
