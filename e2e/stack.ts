import { randomBytes } from 'node:crypto'
import { resolve } from 'node:path'

export const ROOT = resolve(__dirname, '..')
export const WEB_URL = 'http://localhost:18080'
export const SIM_URL = 'http://localhost:18081'

process.env.AUTH_SIM_CONTROL_TOKEN ||= randomBytes(32).toString('hex')

const databaseUrl = process.env.DATABASE_URL
if (!databaseUrl) throw new Error('DATABASE_URL manquante : lancer `make setup`, puis `make e2e`.')
if (!['localhost', '127.0.0.1', '[::1]'].includes(new URL(databaseUrl).hostname)) {
  throw new Error('Les E2E effacent la base : DATABASE_URL doit viser PostgreSQL en local.')
}

export const stackEnv: Record<string, string> = {
  DATABASE_URL: databaseUrl,
  PORT: '18080',
  WEB_DIST_DIR: resolve(ROOT, 'apps/web/dist'),
  ALLOWED_ORIGINS: WEB_URL,
  AUTH_SERVICE_URL: SIM_URL,
  AUTH_TIMEOUT_MS: '3000',
  LOGIN_RATE_LIMIT_PER_MIN: '1000',
  TRUST_PROXY: 'false',
  COOKIE_SECURE: 'false',
  AUTH_SIM_PORT: '18081',
  AUTH_SIM_UNAVAILABLE: 'false',
  AUTH_SIM_TOKEN_TTL: '3600',
  AUTH_SIM_CONTROL_TOKEN: process.env.AUTH_SIM_CONTROL_TOKEN,
}
