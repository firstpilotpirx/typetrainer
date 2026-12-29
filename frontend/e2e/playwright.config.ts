import { defineConfig, devices } from "@playwright/test";

/** Every test runs its own trainer (tests/support/trainer.ts), so tests share nothing. */
export default defineConfig({
  testDir: "tests",
  fullyParallel: true,
  forbidOnly: true,
  reporter: "list",
  use: { ...devices["Desktop Chrome"], timezoneId: "Europe/Berlin", locale: "en-GB" },
  projects: [
    { name: "behavior", testIgnore: "design/**" },
    // Needs the program `kit`: `just page-design`.
    { name: "design", testMatch: "design/**/*.spec.ts" },
  ],
});
