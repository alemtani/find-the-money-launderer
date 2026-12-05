import { mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { defineConfig, devices } from "@playwright/test";

// The real Rust server on the fixture with a fresh SQLite file, behind the Vite dev server's
// proxy (DECISIONS.md, track C). Dev mode is on, for the dev reset's "Discard game".
const apiPort = "8787";
const webPort = "5173";
const database = join(mkdtempSync(join(tmpdir(), "ftml-e2e-")), "games.sqlite");

export default defineConfig({
  testDir: "e2e",
  outputDir: "test-results",
  forbidOnly: !!process.env.CI,
  reporter: process.env.CI ? [["list"], ["html", { open: "never" }]] : "list",
  use: {
    baseURL: `http://localhost:${webPort}`,
    video: process.env.CI ? "on" : "off",
  },
  projects: [
    { name: "phone", use: { ...devices["Pixel 7"] } },
    { name: "desktop", use: { ...devices["Desktop Chrome"], deviceScaleFactor: 2 } },
  ],
  webServer: [
    {
      command: "cargo run --locked -p server",
      cwd: "..",
      env: {
        SCENARIOS_DIR: "fixtures/scenarios",
        DATABASE_PATH: database,
        PORT: apiPort,
        DEV_MODE: "1",
      },
      // Unauthenticated, so 401: Playwright counts that as up.
      url: `http://localhost:${apiPort}/api/v1/scenarios`,
      timeout: 300_000,
      reuseExistingServer: false,
    },
    {
      command: `npx vite --port ${webPort} --strictPort`,
      env: { API_PORT: apiPort },
      url: `http://localhost:${webPort}`,
      reuseExistingServer: false,
    },
  ],
});
