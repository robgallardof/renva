import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

export default defineConfig({
  base: process.env.VITE_BASE_PATH || "/",
  plugins: [react()],
  server: {
    port: 1421,
    strictPort: true,
  },
  worker: {
    format: "es",
  },
  build: {
    target: "es2022",
  },
});
