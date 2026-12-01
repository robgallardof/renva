# Working in Renva

Keep Rust dependencies pointing inward: `crates/core-domain` defines types, magic-byte detection, and contracts; `crates/core-*` implement pure transformations compiled to both native targets and `wasm32-unknown-unknown`; `crates/wasm-bridge` and `src-tauri` only adapt the boundary.

Process all user files 100% locally. Never upload user files, execute embedded scripts, or bypass path safety (always enforce Zip Slip and extraction size limits). Report lossy conversions, extension mismatches, and format limits visibly.

Preserve both ES and EN UI strings, both Dark and Light themes, and touch-friendly navigation at narrow mobile widths (320px+). Start clean with zero preloaded demo files. Never claim a tool or format is implemented if only its roadmap entry exists.

Run Rust workspace tests (`cargo test`), WASM build (`pnpm run wasm:build`), Vitest (`pnpm test`), production build (`pnpm run build`), and Playwright E2E (`pnpm run test:e2e`) for changes.

Do not publish or push without user instructions. Do not commit `node_modules`, `dist`, `target`, `src/wasm-pkg`, or user files.
