import react from "@vitejs/plugin-react";
import { defineConfig } from "vitest/config";

// The dev server proxies the API, so the app and the API share an origin and need no CORS
// (DECISIONS.md, track C).
const apiPort = process.env.API_PORT ?? "8080";

export default defineConfig({
  plugins: [react()],
  server: {
    proxy: { "/api": `http://localhost:${apiPort}` },
  },
  test: {
    include: ["src/**/*.test.ts"],
  },
});
