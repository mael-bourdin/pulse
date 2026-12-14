import { expect, test } from '@playwright/test'
import { LEA, expectAccessible, login, seed } from './helpers'

// Contenus éditoriaux de l'administration (F6-R08, SHOULD) : ACC-ADM-07.
test.beforeEach(seed)

test('ACC-ADM-07 — Léa crée, publie puis remet en brouillon un contenu', async ({ page }) => {
  await login(page, LEA)
  await page.getByRole('link', { name: 'Contenus (secondaire)' }).click()
  await expect(page).toHaveURL(/\/admin\/contenus$/)
  await expect(page.getByRole('table', { name: 'Contenus éditoriaux' })).toBeVisible()
  await expectAccessible(page)

  // Annuler rend le focus au bouton qui a ouvert le panneau, Safari compris.
  const create = page.getByRole('button', { name: '+ Créer un contenu' })
  await create.click()
  await page.getByRole('button', { name: 'Annuler' }).click()
  await expect(create).toBeFocused()

  await create.click()
  await page.getByRole('button', { name: 'Enregistrer' }).click()
  await expect(page.getByLabel('Titre')).toBeFocused()

  await page.getByLabel('Titre').fill('Marcher après le déjeuner')
  await page.getByLabel('Type').selectOption({ label: 'Conseil' })
  await page.getByLabel('Thème').selectOption({ label: 'Activité' })
  await page.getByLabel('Statut').selectOption({ label: 'Brouillon' })
  await page.getByRole('button', { name: 'Enregistrer' }).click()
  await expect(page.getByRole('status').filter({ hasText: 'Contenu créé.' })).toBeVisible()
  const row = page.getByRole('row', { name: /Marcher après le déjeuner/ })
  await expect(row).toContainText('Brouillon')
  await expect(row).toContainText('—')

  await page.getByRole('button', { name: 'Modifier Marcher après le déjeuner' }).click()
  await page.getByLabel('Statut').selectOption({ label: 'Publié' })
  await page.getByRole('button', { name: 'Enregistrer' }).click()
  await expect(page.getByRole('status').filter({ hasText: 'Contenu modifié.' })).toBeVisible()
  await expect(row).toContainText('Publié')
  await expect(row).not.toContainText('—')
})
