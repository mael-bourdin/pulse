import { expect, test } from '@playwright/test'
import { ALEX, SAMIRA, demoPassword, expectAccessible, login, seed } from './helpers'

test.beforeAll(seed)

test('REC-06 — préférences pref-001 affichées, modifiées et conservées', async ({ page }) => {
  await login(page, ALEX)
  await page.goto('/preferences')

  const theme = page.getByLabel('Thème prioritaire')
  const frequency = page.getByLabel('Fréquence de rappel')
  await expect(theme).toHaveValue('ACTIVITE')
  await expect(frequency).toHaveValue('QUOTIDIEN')
  await expect(page.getByLabel('Moment préféré')).toHaveValue('MATIN')
  await expectAccessible(page)

  await theme.selectOption({ label: 'Sommeil' })
  await frequency.selectOption({ label: 'Hebdomadaire' })
  await page.getByRole('button', { name: 'Enregistrer les modifications' }).click()
  await expect(page.getByRole('status').filter({ hasText: /enregistrées/ })).toBeVisible()

  await page.reload()
  await expect(theme).toHaveValue('SOMMEIL')
  await expect(frequency).toHaveValue('HEBDOMADAIRE')
})

test('F2-R01 — changer de compte dans le même onglet ne montre pas les préférences précédentes', async ({ page }) => {
  await login(page, ALEX)
  await page.goto('/preferences')
  await expect(page.getByLabel('Thème prioritaire')).toBeVisible()

  await page.context().clearCookies()
  await page.getByRole('button', { name: 'Enregistrer les modifications' }).click()
  await expect(page).toHaveURL(/\/connexion/)

  let release = () => {}
  const held = new Promise<void>((resolve) => (release = resolve))
  await page.route('**/api/v1/me/preferences', async (route) => {
    await held
    await route.continue()
  })

  await page.getByLabel('Adresse e-mail').fill(SAMIRA)
  await page.getByLabel('Mot de passe').fill(demoPassword(SAMIRA))
  await page.getByRole('button', { name: 'Se connecter' }).click()
  await expect(page.getByRole('button', { name: 'Se déconnecter' })).toBeVisible()
  if (!page.url().endsWith('/preferences')) await page.getByRole('link', { name: 'Préférences' }).click()
  await expect(page.getByRole('heading', { name: 'Mes préférences' })).toBeVisible()
  await expect(page.getByLabel('Thème prioritaire')).toHaveCount(0)

  release()
  await expect(page.getByLabel('Thème prioritaire')).toBeVisible()
  await expect(page.getByText(SAMIRA)).toBeVisible()
})
