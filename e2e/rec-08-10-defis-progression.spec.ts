import { expect, test } from '@playwright/test'
import { ALEX, expectAccessible, login, seed } from './helpers'

test.beforeEach(seed)

test('REC-08 — Alex rejoint chl-005, puis le quitte', async ({ page }) => {
  await login(page, ALEX)
  await page.goto('/defis/chl-005')
  await page.getByRole('button', { name: 'Rejoindre le défi' }).click()
  await expect(page.getByText('Défi rejoint.')).toBeVisible()
  await expect(page.getByText('Statut : En cours')).toBeVisible()
  await expectAccessible(page)

  await page.goto('/progression')
  const indicators = page.getByRole('list', { name: 'Indicateurs' }).getByRole('listitem')
  await expect(indicators.filter({ hasText: 'Défis actifs' })).toContainText('2')

  await page.goto('/defis/chl-005')
  await page.getByRole('button', { name: 'Quitter le défi' }).click()
  await page.getByRole('button', { name: 'Oui, quitter' }).click()
  await expect(page.getByText('Statut : Quittée')).toBeVisible()
})

test('ACC-CHAL-02 — chaque défi porte son statut en toutes lettres', async ({ page }) => {
  await login(page, ALEX)
  await page.goto('/defis')
  const challenges = page.getByRole('list', { name: 'Liste des défis' }).getByRole('listitem')
  await expect(challenges).toHaveCount(6)
  for (const [status, count] of [['Ouvert', 3], ['À venir', 2], ['Terminé', 1]] as const) {
    const label = page.getByText(status, { exact: true })
    await expect(challenges.filter({ has: label })).toHaveCount(count)
  }
})

test("REC-09 — chl-004 terminé, refusé à l'écran et par l'API", async ({ page }) => {
  const reason = "Ce défi est terminé : il n'est plus possible de le rejoindre."
  await login(page, ALEX)
  await page.goto('/defis/chl-004')
  await expect(page.getByText(reason)).toBeVisible()
  await expect(page.getByRole('button', { name: /Rejoindre/ })).toHaveCount(0)

  const refused = await page.request.post('/api/v1/me/challenges/chl-004/join', {
    headers: { Origin: new URL(page.url()).origin },
  })
  expect(refused.status()).toBe(409)
  expect(await refused.json()).toMatchObject({ code: 'CHALLENGE_NOT_JOINABLE', message: reason })
})

test("REC-10 — synthèse d'Alex conforme à HAC-DATA-001", async ({ page }) => {
  await login(page, ALEX)
  await page.goto('/progression')
  await expect(page.getByText('Semaine du 9 au 15 février')).toBeVisible()

  const indicators = page.getByRole('list', { name: 'Indicateurs' }).getByRole('listitem')
  await expect(indicators).toHaveCount(6)
  for (const [name, value] of [
    ['Jours actifs', '5 jours'],
    ['Série en cours', '4 jours'],
    ['Check-ins bien-être', 'Pas encore de donnée sur cette période.'],
    ['Jours objectif hydratation', 'Pas encore de donnée sur cette période.'],
    ['Objectifs actifs', '2'],
    ['Défis actifs', '1'],
  ] as const) {
    await expect(indicators.filter({ hasText: name })).toContainText(value)
  }

  await expect(page.getByRole('progressbar', { name: /8000 pas/ })).toHaveAttribute('value', '78')
  await expect(page.getByRole('progressbar', { name: /7 h 30/ })).toHaveAttribute('value', '95')
  await expect(page.getByText(/7\s800 pas\/jour/)).toBeVisible()
  await expect(page.getByText('Aucun classement entre salariés.')).toBeVisible()
  await expectAccessible(page)
})
