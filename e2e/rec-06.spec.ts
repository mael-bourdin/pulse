import { expect, test } from '@playwright/test'
import { ALEX, SAMIRA, expectAccessible, login, seed } from './helpers'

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

  await login(page, SAMIRA)
  await page.getByRole('link', { name: 'Préférences' }).click()
  await expect(page.getByText(SAMIRA)).toBeVisible()
  await expect(page.getByText(ALEX)).toHaveCount(0)
})
