import type { Category, ChallengeStatus, ParticipationStatus } from './types'

export const STATUS_LABELS: Record<ChallengeStatus, string> = {
  OPEN: 'Ouvert',
  UPCOMING: 'À venir',
  CLOSED: 'Terminé',
}

export const CATEGORY_LABELS: Record<Category, string> = {
  ACTIVITE: 'Activité',
  SOMMEIL: 'Sommeil',
  HYDRATATION: 'Hydratation',
  STRESS: 'Stress',
  NUTRITION: 'Nutrition',
}

export const PARTICIPATION_LABELS: Record<ParticipationStatus, string> = {
  ACTIVE: 'En cours',
  LEFT: 'Quittée',
  COMPLETED: 'Terminée',
}

const MONTHS = [
  'janvier', 'février', 'mars', 'avril', 'mai', 'juin',
  'juillet', 'août', 'septembre', 'octobre', 'novembre', 'décembre',
]

/** « 2026-02-01 » → « 1 février 2026 ». Jamais de `new Date()` sur une date seule : elle
 *  serait lue à minuit UTC (spec/architecture.md → Dates). */
export function formatDate(date: string): string {
  const [year, month, day] = date.split('-').map(Number)
  return `${day} ${MONTHS[(month ?? 1) - 1]} ${year}`
}

export function formatNumber(value: number): string {
  return value.toLocaleString('fr-FR')
}
