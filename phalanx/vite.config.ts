import path from "node:path";
import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

// https://vite.dev/config/
// Tauri 2 expects:
//   - clearScreen disabled so Cargo errors aren't hidden
//   - port 1420 (matches src-tauri/tauri.conf.json devUrl)
//   - host 127.0.0.1 (loopback only)
//   - envPrefix includes TAURI_ENV_* (per Tauri 2 docs)
//
// Plan 02-04: worker.format = 'es' is required so the monaco-yaml YAML
// language worker bundles correctly (RESEARCH §Pitfall 3). Without this,
// Vite outputs the worker as a CommonJS chunk which the browser rejects
// when loaded via `new Worker(..., { type: 'module' })`.
export default defineConfig({
  plugins: [react(), tailwindcss()],
  worker: {
    format: "es",
  },
  resolve: {
    alias: {
      "@": path.resolve(__dirname, "./src"),
    },
  },
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    host: "127.0.0.1",
    watch: {
      // Don't watch the Rust side from Vite — Tauri does that.
      ignored: ["**/src-tauri/**"],
    },
  },
  envPrefix: ["VITE_", "TAURI_ENV_*"],
  build: {
    target: "esnext",
    minify: process.env.TAURI_ENV_DEBUG ? false : "esbuild",
    sourcemap: !!process.env.TAURI_ENV_DEBUG,
  },
});
