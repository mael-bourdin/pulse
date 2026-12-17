import { type Locator, type Page, expect, test } from '@playwright/test'
import { ALEX, LEA, demoPassword, expectAccessible, login, seed } from './helpers'

test.beforeAll(seed)

async function expectScreen(page: Page, path: string, title: string) {
  await test.step(path, async () => {
    await page.goto(path)
    await expect(page.getByRole('heading', { level: 1, name: title })).toBeVisible()
    await page.waitForLoadState('networkidle')
    await expectAccessible(page)
    const viewport = page.viewportSize()
    for (const width of [320, 720, 1440]) {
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

async function tabTo(page: Page, target: Locator) {
  for (let presses = 0; presses < 60; presses++) {
    await page.keyboard.press('Tab')
    const focused = page.locator(':focus')
    if ((await focused.count()) === 0) continue
    await expect(focused, 'contour de focus visible').not.toHaveCSS('outline-style', 'none')
    if (await target.evaluate((element) => element === document.activeElement)) return
  }
  throw new Error(`Inaccessible au clavier : ${target}`)
}

test('Accessibilité AA — connexion et objectif au clavier seul', async ({ page, browserName }) => {
  test.skip(browserName === 'webkit', 'Tab ignore les liens et les boutons dans Safari par défaut')
  const label = 'Marcher au clavier'
  const card = page.getByRole('article', { name: label })
  const button = (name: string) => page.getByRole('button', { name, exact: true })

  await page.goto('/connexion')
  await tabTo(page, page.getByRole('link', { name: 'Aller au contenu' }))
  await tabTo(page, page.getByLabel('Adresse e-mail'))
  await page.keyboard.type(ALEX)
  await tabTo(page, page.getByLabel('Mot de passe'))
  await page.keyboard.type(demoPassword(ALEX))
  await page.keyboard.press('Enter')
  await expect(page.getByRole('heading', { level: 1, name: 'Bonjour Alex' })).toBeVisible()

  await tabTo(page, page.getByRole('link', { name: 'Objectifs', exact: true }))
  await page.keyboard.press('Enter')
  await expect(page.getByRole('heading', { level: 1, name: 'Mes objectifs' })).toBeVisible()
  await tabTo(page, button('+ Nouvel objectif'))
  await page.keyboard.press('Enter')
  await tabTo(page, page.getByLabel('Libellé'))
  await page.keyboard.type(label)
  await tabTo(page, page.getByLabel('Valeur cible'))
  await page.keyboard.type('30')
  await tabTo(page, button('Enregistrer'))
  await page.keyboard.press('Enter')
  await expect(card).toBeVisible()

  await tabTo(page, card.getByRole('button', { name: 'Suspendre' }))
  await page.keyboard.press('Space')
  await expect(card.getByText('Suspendu', { exact: true })).toBeVisible()
})
