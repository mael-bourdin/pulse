import { expect, test } from '@playwright/test'
import { ALEX, THOMAS, expectAccessible, fillLogin, login, seed, setAuthAvailable } from './helpers'

const REFUSED = 'Adresse e-mail ou mot de passe incorrect.'

test.beforeEach(seed)
test.afterEach(() => setAuthAvailable(true))

test("REC-01 — connexion d'Alex", async ({ page }) => {
  await login(page, ALEX)
  await expect(page).toHaveURL('/')
  await expect(page.getByRole('heading', { level: 1, name: 'Bonjour Alex' })).toBeVisible()
  await expectAccessible(page)
})

test('REC-02 — mauvais identifiants, même réponse que le compte existe ou non', async ({ page }) => {
  const responses = []
  for (const email of [ALEX, 'inconnu@demo.healthaicoach.fr']) {
    const response = page.waitForResponse(
      (candidate) => candidate.url().endsWith('/api/v1/session') && candidate.request().method() === 'POST',
    )
    await fillLogin(page, email, 'mauvais-mot-de-passe')
    responses.push({ status: (await response).status(), body: await (await response).json() })
    await expect(page.getByText(REFUSED)).toBeVisible()
    await expect(page.locator('.alert--error')).toHaveCSS('background-color', 'rgb(253, 236, 234)')
  }
  expect(responses[0]?.status).toBe(401)
  expect(responses[1]).toEqual(responses[0])
  await expectAccessible(page)
})

test('REC-03 — compte désactivé de Thomas Roy', async ({ page }) => {
  await fillLogin(page, THOMAS)
  await expect(page.getByText("Ce compte n'est pas autorisé à accéder à PULSE.")).toBeVisible()
  await expect(page).toHaveURL(/\/connexion/)
})

test("REC-04 — service d'authentification indisponible, puis rétabli", async ({ page }) => {
  await login(page, ALEX)

  await setAuthAvailable(false)
  await page.reload()
  await expect(page.getByText('Service momentanément indisponible')).toBeVisible()
  await expectAccessible(page)

  await setAuthAvailable(true)
  await page.getByRole('button', { name: 'Réessayer' }).click()
  await page.getByRole('button', { name: 'Se déconnecter' }).click()
  await expect(page).toHaveURL(/\/connexion/)

  await setAuthAvailable(false)
  await fillLogin(page, ALEX)
  await expect(page.getByText('Le service de connexion est momentanément indisponible.')).toBeVisible()

  await setAuthAvailable(true)
  await login(page, ALEX)
})

test('REC-05 — session vérifiée au rechargement, jeton invisible pour JavaScript', async ({ page }) => {
  await login(page, ALEX)
  const session = page.waitForResponse('**/api/v1/session')
  await page.reload()
  expect((await session).status()).toBe(200)
  await expect(page.getByText('Alex Martin')).toBeVisible()
  expect(await page.evaluate(() => document.cookie)).not.toContain('pulse_session')
})
