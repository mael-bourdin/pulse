import { expect, test } from '@playwright/test'
import { ALEX, LEA, expectAccessible, login, seed } from './helpers'

// Administration des défis (F6) : REC-11, REC-12 et REC-13 de HAC-ACC-001.
test.beforeEach(seed)

test("REC-11 — Léa accède à l'administration des défis", async ({ page }) => {
  await login(page, LEA)
  await expect(page).toHaveURL(/\/admin$/)
  await expect(page.getByRole('heading', { level: 1, name: 'Administration PULSE' })).toBeVisible()
  await expect(page.getByText('Léa Bernard • FUNCTIONAL_ADMIN')).toBeVisible()

  const rows = page.getByRole('table', { name: 'Défis proposés aux utilisateurs' }).getByRole('row')
  await expect(rows).toHaveCount(7) // en-tête + 6 défis du seed
  await expect(page.getByRole('button', { name: 'Modifier 10 000 pas ensemble' })).toBeVisible()
  await expect(page.getByRole('button', { name: 'Consulter Pause respiration' })).toBeVisible()
  await expect(page.getByText("L'administration fonctionnelle ne donne aucun accès")).toBeVisible()
  await expectAccessible(page)
})

test("REC-12 — un USER est refusé sur l'administration, à l'écran et en appel direct", async ({ page }) => {
  await login(page, ALEX)

  await page.goto('/admin')
  await expect(page).toHaveURL(/\/acces-refuse$/)
  await expect(page.getByRole('heading', { level: 1, name: 'Droits insuffisants' })).toBeVisible()

  // Appel direct de l'API avec la session d'Alex : le contrôle est côté serveur (F6-R01).
  const list = await page.request.get('/api/v1/admin/challenges')
  expect(list.status()).toBe(403)
  expect((await list.json()).code).toBe('FORBIDDEN')
  const create = await page.request.post('/api/v1/admin/challenges', {
    data: { title: 'Intrus' },
    headers: { Origin: new URL(page.url()).origin },
  })
  expect(create.status()).toBe(403)
})

test('REC-13 — Léa crée puis modifie un défi, visible ensuite côté utilisateur', async ({ page }) => {
  await login(page, LEA)

  // Annuler rend le focus au bouton qui a ouvert le panneau (clavier).
  const create = page.getByRole('button', { name: '+ Créer un défi' })
  await create.click()
  await page.getByRole('button', { name: 'Annuler' }).click()
  await expect(create).toBeFocused()

  await create.click()
  await page.getByLabel('Cible').fill('abc')
  await page.getByRole('button', { name: 'Enregistrer' }).click()
  await expect(page.getByLabel('Titre')).toBeFocused()
  await expect(page.getByText('La valeur cible doit être un nombre supérieur à 0.')).toBeVisible()

  await page.getByLabel('Titre').fill('Hydratation de printemps')
  await page.getByLabel('Catégorie').selectOption({ label: 'Hydratation' })
  await page.getByLabel('Statut').selectOption({ label: 'Ouvert' })
  await page.getByLabel('Description').fill("Boire 1,5 L d'eau par jour")
  await page.getByLabel('Date de début').fill('2026-03-01')
  await page.getByLabel('Date de fin').fill('2026-02-01')
  await page.getByLabel('Cible').fill('1,5')
  await page.getByLabel('Unité').selectOption('L/jour')
  await page.getByRole('button', { name: 'Enregistrer' }).click()
  await expect(page.getByText('La date de fin doit suivre la date de début.')).toBeVisible()
  await expect(page.getByLabel('Date de fin')).toBeFocused()

  await page.getByLabel('Date de fin').fill('2026-03-31')
  await page.getByRole('button', { name: 'Enregistrer' }).click()
  await expect(page.getByRole('status').filter({ hasText: 'Défi créé.' })).toBeVisible()
  await expect(page.getByRole('cell', { name: 'Hydratation de printemps', exact: true })).toBeVisible()

  await page.getByRole('button', { name: 'Modifier Hydratation de printemps' }).click()
  await page.getByLabel('Titre').fill("Hydratation d'avril")
  await page.getByRole('button', { name: 'Enregistrer' }).click()
  await expect(page.getByRole('status').filter({ hasText: 'Défi modifié.' })).toBeVisible()
  await expect(page.getByRole('cell', { name: "Hydratation d'avril", exact: true })).toBeVisible()

  // Un défi terminé se consulte mais ne se modifie pas (F6-R06).
  await page.getByRole('button', { name: 'Consulter Pause respiration' }).click()
  await expect(page.getByText('Ce défi est terminé : il est consultable mais plus modifiable.')).toBeVisible()
  await expect(page.getByLabel('Titre')).toBeDisabled()
  await expect(page.getByRole('button', { name: 'Enregistrer' })).toHaveCount(0)

  // Le résultat est consultable côté utilisateurs (F6-R05).
  await page.getByRole('button', { name: 'Se déconnecter' }).click()
  await login(page, ALEX)
  await page.goto('/defis')
  await expect(page.getByText("Hydratation d'avril")).toBeVisible()
})
