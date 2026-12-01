import { execFileSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";

const root = process.cwd();
const outDir = path.join(root, "src", "wasm-pkg");
fs.mkdirSync(outDir, { recursive: true });

execFileSync(
  "cargo",
  ["build", "-p", "renva-wasm-bridge", "--target", "wasm32-unknown-unknown", "--release"],
  { cwd: root, stdio: "inherit" },
);

const wasmPath = path.join(
  root,
  "target",
  "wasm32-unknown-unknown",
  "release",
  "renva_wasm_bridge.wasm",
);

execFileSync(
  "wasm-bindgen",
  ["--target", "web", "--out-dir", outDir, wasmPath],
  { cwd: root, stdio: "inherit" },
);

console.log("WASM package built into src/wasm-pkg");
