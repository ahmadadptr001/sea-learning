import { defineConfig, devices } from "@playwright/test"

const port = Number(process.env.SEA_TEST_PORT ?? 3198)
if (!Number.isInteger(port) || port < 1 || port > 65535) throw new Error("SEA_TEST_PORT tidak valid.")
const baseURL = "http://127.0.0.1:" + port

export default defineConfig({
  testDir: "./tests",
  outputDir: port === 3198 ? "./test-results" : "../target/e2e/results-" + port,
  workers: 1,
  forbidOnly: !!process.env.CI,
  timeout: 90_000,
  expect: { timeout: 12_000 },
  reporter: "list",
  use: {
    baseURL,
    actionTimeout: 15_000,
    timezoneId: "Asia/Makassar",
    screenshot: "only-on-failure",
  },
  projects: [
    { name: "chromium", use: { ...devices["Desktop Chrome"] } },
    { name: "firefox", use: { ...devices["Desktop Firefox"] } },
    { name: "webkit", use: { ...devices["Desktop Safari"] } },
  ],
  // Each run has its own local SQLite database and file store, with email off.
  globalSetup: "./test-server.cjs",
})
