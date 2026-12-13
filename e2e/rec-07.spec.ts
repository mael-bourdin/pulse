import { expect, test } from '@playwright/test'
import { ALEX, expectAccessible, login, seed } from './helpers'

test.beforeAll(seed)

test("REC-07 — cycle complet d'un objectif", async ({ page }) => {
  const label = "Faire 30 minutes d'activité"
  const card = page.getByRole('article', { name: label })
  const notice = (text: string) => page.getByRole('status').filter({ hasText: text })

  await login(page, ALEX)
  await page.goto('/objectifs')
  await page.getByRole('button', { name: '+ Nouvel objectif' }).click()
  await page.getByLabel('Libellé').fill(label)
  await page.getByLabel('Valeur cible').fill('0')
  await page.getByRole('button', { name: 'Enregistrer' }).click()
  await expect(page.getByText('La valeur cible doit être un nombre supérieur à 0.')).toBeVisible()
  await expectAccessible(page)

  await page.getByLabel('Valeur cible').fill('30')
  await page.getByRole('button', { name: 'Enregistrer' }).click()
  await expect(notice('Objectif créé.')).toBeVisible()

  await card.getByLabel('Nouvelle valeur').fill('15')
  await card.getByRole('button', { name: 'Mettre à jour' }).click()
  await expect(card.getByText('15 / 30 min/jour')).toBeVisible()
  await expect(card.getByRole('progressbar')).toHaveAttribute('value', '50')

  await card.getByRole('button', { name: 'Suspendre' }).click()
  await expect(card.getByText('Suspendu', { exact: true })).toBeVisible()
  await expect(card.getByLabel('Nouvelle valeur')).toHaveCount(0)

  await card.getByRole('button', { name: 'Réactiver' }).click()
  await expect(card.getByText('Actif', { exact: true })).toBeVisible()

  await card.getByRole('button', { name: 'Clôturer' }).click()
  await card.getByRole('button', { name: 'Oui, clôturer' }).click()
  await expect(card.getByText('Clôturé', { exact: true })).toBeVisible()
  await expect(card.getByRole('button')).toHaveCount(0)

  await page.reload()
  await expect(card.getByText('Clôturé', { exact: true })).toBeVisible()
  await expect(card.getByText('15 / 30 min/jour')).toBeVisible()
})
