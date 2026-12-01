import { defineConfig } from "@playwright/test";

export default defineConfig({
  testDir: "./tests",
  use: {
    baseURL: "http://127.0.0.1:1421",
    viewport: { width: 1280, height: 860 },
    launchOptions: { executablePath: process.env.RENVA_TEST_BROWSER },
  },
  webServer: {
    command: "pnpm run preview",
    url: "http://127.0.0.1:1421",
    reuseExistingServer: !process.env.CI,
  },
  workers: 1,
});
