import { type Page, expect, test } from '@playwright/test'
import { ALEX, LEA, expectAccessible, login, seed } from './helpers'

test.beforeAll(seed)

async function expectScreen(page: Page, path: string, title: string) {
  await test.step(path, async () => {
    await page.goto(path)
    await expect(page.getByRole('heading', { level: 1, name: title })).toBeVisible()
    await page.waitForLoadState('networkidle')
    await expectAccessible(page)
    const viewport = page.viewportSize()
    for (const width of [320, 1440]) {
      await page.setViewportSize({ width, height: 900 })
      const overflow = await page.evaluate(
        () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
      )
      expect(overflow, `défilement horizontal à ${width} px`).toBeLessThanOrEqual(0)
    }
    if (viewport) await page.setViewportSize(viewport)
  })
}

test('Accessibilité AA — hors session', async ({ page }) => {
  await expectScreen(page, '/connexion', 'Se connecter')
})

test("Accessibilité AA — espace d'Alex", async ({ page }) => {
  await login(page, ALEX)
  await expectScreen(page, '/', 'Bonjour Alex')
  await expectScreen(page, '/objectifs', 'Mes objectifs')
  await expectScreen(page, '/defis', 'Défis disponibles')
  await expectScreen(page, '/progression', 'Ma progression')
  await expectScreen(page, '/preferences', 'Mes préférences')
  await expectScreen(page, '/admin', 'Droits insuffisants')
})

test('Accessibilité AA — administration de Léa', async ({ page }) => {
  await login(page, LEA)
  await expectScreen(page, '/admin', 'Administration PULSE')
  await expectScreen(page, '/admin/contenus', 'Administration PULSE')
})
