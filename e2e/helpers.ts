import { execFileSync } from 'node:child_process'
import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import AxeBuilder from '@axe-core/playwright'
import { type Page, expect } from '@playwright/test'
import { ROOT, SIM_URL, stackEnv } from './stack'

export const ALEX = 'alex.martin@demo.healthaicoach.fr'
export const SAMIRA = 'samira.benali@demo.healthaicoach.fr'
export const THOMAS = 'thomas.roy@demo.healthaicoach.fr'
export const LEA = 'lea.bernard@demo.healthaicoach.fr'

export function seed() {
  execFileSync('cargo', ['run', '--quiet', '-p', 'pulse-api', '--', 'seed', '--reset'], {
    cwd: ROOT,
    env: { ...process.env, ...stackEnv },
  })
}

export function demoPassword(email: string): string {
  const readme = readFileSync(resolve(ROOT, 'README.md'), 'utf8')
  const row = readme.split('\n').find((line) => line.startsWith(`| ${email} |`))
  const password = row?.match(/`([^`]+)`/)?.[1]
  if (!password) throw new Error(`Mot de passe de démo introuvable dans README.md pour ${email}`)
  return password
}

export async function fillLogin(page: Page, email: string, password = demoPassword(email)) {
  await page.goto('/connexion')
  await page.getByLabel('Adresse e-mail').fill(email)
  await page.getByLabel('Mot de passe').fill(password)
  await page.getByRole('button', { name: 'Se connecter' }).click()
}

export async function login(page: Page, email: string) {
  await fillLogin(page, email)
  await expect(page.getByRole('button', { name: 'Se déconnecter' })).toBeVisible()
}

export async function openFromMenu(page: Page, name: string) {
  const menu = page.getByRole('button', { name: 'Menu' })
  if (await menu.isVisible()) await menu.click()
  await page.getByRole('link', { name }).click()
}

export async function setAuthAvailable(available: boolean) {
  const response = await fetch(`${SIM_URL}/__control/availability`, {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
      'X-Control-Token': stackEnv.AUTH_SIM_CONTROL_TOKEN ?? '',
    },
    body: JSON.stringify({ available }),
  })
  if (!response.ok) throw new Error(`/__control/availability a répondu ${response.status}`)
}

export async function expectAccessible(page: Page) {
  const { violations } = await new AxeBuilder({ page })
    .withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa'])
    .analyze()
  expect(violations.map(({ id, nodes }) => `${id} : ${nodes.map((node) => node.target.join(' ')).join(', ')}`)).toEqual([])
}
