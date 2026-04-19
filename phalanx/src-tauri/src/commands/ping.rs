//! Foundation `ping` command — proves typed IPC works end to end.
//! Frontend calls `commands.ping()` from the generated `src/ipc/bindings.ts`
//! and receives `"pong"`.

/// Smoke-test command. Returns the literal string `"pong"`.
#[tauri::command]
#[specta::specta]
pub async fn ping() -> Result<String, String> {
    Ok("pong".to_string())
}
