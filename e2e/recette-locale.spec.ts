import { type Page, expect, test } from '@playwright/test'
import { ALEX, LEA, THOMAS, expectAccessible, fillLogin, login, seed, setAuthAvailable } from './helpers'

test.beforeEach(seed)
test.afterEach(() => setAuthAvailable(true))

test('REC-01', async ({ page }) => {
  await login(page, ALEX)
  await expect(page).toHaveURL('/')
  await expect(page.getByRole('heading', { name: 'Bonjour Alex' })).toBeVisible()
  await expect(page.getByText('2 actifs')).toBeVisible()
  await expectAccessible(page)
})

test('REC-02', async ({ page }) => {
  await fillLogin(page, ALEX, 'mauvais-mot-de-passe')
  await expect(page.getByText('Adresse e-mail ou mot de passe incorrect.')).toBeVisible()
  await expectAccessible(page)
  await fillLogin(page, 'inconnu@demo.healthaicoach.fr', 'mauvais-mot-de-passe')
  await expect(page.getByText('Adresse e-mail ou mot de passe incorrect.')).toBeVisible()
})

test('REC-03', async ({ page }) => {
  await fillLogin(page, THOMAS)
  await expect(page.getByText("Ce compte n'est pas autorisé à accéder à PULSE.")).toBeVisible()
  await expect(page).toHaveURL(/connexion/)
})

test('REC-04', async ({ page }) => {
  await login(page, ALEX)
  await setAuthAvailable(false)
  await page.reload()
  await expect(page.getByText('Service momentanément indisponible')).toBeVisible()
  await expectAccessible(page)
  await setAuthAvailable(true)
  await page.getByRole('button', { name: 'Réessayer' }).click()
  await expect(page.getByRole('button', { name: 'Se déconnecter' })).toBeVisible()
  await page.getByRole('button', { name: 'Se déconnecter' }).click()
  await expect(page).toHaveURL(/connexion/)
  await setAuthAvailable(false)
  await fillLogin(page, ALEX)
  await expect(page.getByText('Le service de connexion est momentanément indisponible.')).toBeVisible()
})

test('REC-05', async ({ page }) => {
  await login(page, ALEX)
  const session = page.waitForResponse('**/api/v1/session')
  await page.reload()
  expect((await session).status()).toBe(200)
  await expect(page.getByText('Alex Martin')).toBeVisible()
  expect(await page.evaluate(() => document.cookie)).not.toContain('pulse_session')
})

test('REC-08 et quitter', async ({ page }) => {
  await login(page, ALEX)
  await page.goto('/defis/chl-005')
  await page.getByRole('button', { name: 'Rejoindre le défi' }).click()
  await expect(page.getByText('Défi rejoint.')).toBeVisible()
  await expect(page.getByText('Statut : En cours')).toBeVisible()
  await expectAccessible(page)
  await page.getByRole('button', { name: 'Quitter le défi' }).click()
  await page.getByRole('button', { name: 'Oui, quitter' }).click()
  await expect(page.getByText('Statut : Quittée')).toBeVisible()
})

test('REC-09', async ({ page }) => {
  await login(page, ALEX)
  await page.goto('/defis/chl-004')
  await expect(page.getByText("Ce défi est terminé : il n'est plus possible de le rejoindre.")).toBeVisible()
  await expect(page.getByRole('button', { name: /Rejoindre/ })).toHaveCount(0)
  const refused = await page.evaluate(async () => {
    const response = await fetch('/api/v1/me/challenges/chl-004/join', { method: 'POST', headers: { 'Content-Type': 'application/json' } })
    return response.status
  })
  expect(refused).toBe(409)
})

test('REC-10', async ({ page }) => {
  await login(page, ALEX)
  await page.goto('/progression')
  const tiles = page.getByRole('list', { name: 'Indicateurs' }).getByRole('listitem')
  await expect(tiles).toHaveCount(6)
  console.log(await tiles.allInnerTexts())
  await expectAccessible(page)
})

test('REC-11 et REC-13', async ({ page }) => {
  const title = 'Dix minutes dehors'
  await login(page, LEA)
  await expect(page).toHaveURL(/admin/)
  await expect(page.getByRole('heading', { name: 'Administration PULSE' })).toBeVisible()
  await page.getByRole('button', { name: '+ Créer un défi' }).click()
  await page.getByLabel('Titre').fill(title)
  await page.getByLabel('Catégorie').selectOption('ACTIVITE')
  await page.getByLabel('Statut').selectOption('OPEN')
  await page.getByLabel('Description').fill('Marcher dix minutes dehors chaque jour.')
  await page.getByLabel('Date de début').fill('2026-12-01')
  await page.getByLabel('Date de fin').fill('2026-12-31')
  await page.getByLabel('Cible').fill('10')
  await page.getByLabel('Unité').selectOption({ index: 1 })
  await expectAccessible(page)
  await page.getByRole('button', { name: 'Enregistrer' }).click()
  await expect(page.getByText('Défi créé.')).toBeVisible()
  await page.getByRole('button', { name: `Modifier ${title}` }).click()
  await page.getByLabel('Cible').fill('15')
  await page.getByRole('button', { name: 'Enregistrer' }).click()
  await expect(page.getByText('Défi modifié.')).toBeVisible()
  await page.getByRole('button', { name: 'Se déconnecter' }).click()
  await login(page, ALEX)
  await page.goto('/defis')
  await expect(page.getByRole('list', { name: 'Liste des défis' }).getByText(title)).toBeVisible()
})

test('REC-12', async ({ page }) => {
  await login(page, ALEX)
  await page.goto('/admin')
  await expect(page.getByRole('heading', { name: 'Droits insuffisants' })).toBeVisible()
  expect((await page.request.get('/api/v1/admin/challenges')).status()).toBe(403)
  await expectAccessible(page)
})

const shot = (page: Page, name: string) =>
  page.screenshot({ path: `../../../shots/${test.info().project.name}-${name}.png`, fullPage: true })

test('écrans', async ({ page }) => {
  await page.goto('/connexion')
  const check = async (name: string) => {
    await expect(page.getByRole('heading', { level: 1 })).toBeVisible()
    await page.waitForLoadState('networkidle')
    await shot(page, name)
    const overflow = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth)
    expect.soft(overflow, `débordement ${name}`).toBeLessThanOrEqual(0)
    try { await expectAccessible(page) } catch (error) { expect.soft(String(error), name).toBe('') }
  }
  await check('connexion')
  await fillLogin(page, ALEX, 'mauvais-mot-de-passe')
  await expect(page.getByText('Adresse e-mail ou mot de passe incorrect.')).toBeVisible()
  await check('connexion-erreur')
  await login(page, ALEX)
  for (const [path, name] of [['/', 'espace'], ['/objectifs', 'objectifs'], ['/defis', 'defis'], ['/progression', 'progression'], ['/preferences', 'preferences'], ['/inconnu', 'introuvable']] as const) {
    await page.goto(path)
    await check(name)
  }
  await page.getByRole('button', { name: 'Se déconnecter' }).click()
  await expect(page).toHaveURL(/connexion/)
  await login(page, LEA)
  await check('admin')
})
