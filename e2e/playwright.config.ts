import { defineConfig, devices } from '@playwright/test'
import { ROOT, SIM_URL, WEB_URL, stackEnv } from './stack'

export default defineConfig({
  testDir: '.',
  outputDir: '../test-results',
  fullyParallel: false,
  workers: 1,
  retries: 0,
  forbidOnly: Boolean(process.env.CI),
  reporter: [['list'], ['html', { open: 'never', outputFolder: '../playwright-report' }]],
  use: {
    baseURL: WEB_URL,
    locale: 'fr-FR',
    timezoneId: 'Europe/Paris',
    screenshot: 'only-on-failure',
    trace: 'retain-on-failure',
  },
  projects: [
    { name: 'chromium', use: { ...devices['Desktop Chrome'] } },
    { name: 'webkit', use: { ...devices['Desktop Safari'] } },
    { name: 'mobile', use: { ...devices['iPhone 14'] } },
  ],
  webServer: [
    { command: 'cargo run --quiet -p auth-simulator', cwd: ROOT, env: stackEnv, url: `${SIM_URL}/health` },
    { command: 'cargo run --quiet -p pulse-api', cwd: ROOT, env: stackEnv, url: `${WEB_URL}/health` },
  ],
})
