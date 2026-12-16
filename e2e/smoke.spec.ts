import { expect, test } from '@playwright/test'
import { seed, setAuthAvailable } from './helpers'
import { SIM_URL } from './stack'

test.beforeAll(seed)

test('ACC-GEN-01 — la stack locale répond', async ({ page, request }) => {
  expect((await request.get('/health')).status()).toBe(200)
  await page.goto('/')
  await expect(page).toHaveTitle(/PULSE/)
})

test('F1-R07 — le 503 se pilote depuis les tests', async ({ request }) => {
  const me = () => request.get(`${SIM_URL}/api/v1/auth/me`)
  await setAuthAvailable(false)
  try {
    expect((await me()).status()).toBe(503)
  } finally {
    await setAuthAvailable(true)
  }
  expect((await me()).status()).toBe(401)
})
