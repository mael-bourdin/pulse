// Défi vu par l'administration : réponse `Challenge` de spec/api/endpoints.md.

export type Category = 'ACTIVITE' | 'SOMMEIL' | 'HYDRATATION' | 'STRESS' | 'NUTRITION'
export type ChallengeStatus = 'OPEN' | 'UPCOMING' | 'CLOSED'

/** Les 9 unités de F3-R11, dans l'ordre de la spec. */
export const UNITS = [
  'pas/jour',
  'min/jour',
  'min/semaine',
  'h/nuit',
  'L/jour',
  'séances/jour',
  'séances/semaine',
  'jours/semaine',
  'portions/jour',
] as const
export type Unit = (typeof UNITS)[number]

export interface Challenge {
  challengeId: string
  title: string
  category: Category
  description: string
  startDate: string
  endDate: string
  targetValue: number
  unit: Unit
  status: ChallengeStatus
}

/** Corps de `POST` et `PUT /admin/challenges` : tout sauf l'identifiant. */
export type ChallengeInput = Omit<Challenge, 'challengeId'>

export const CATEGORY_LABELS: Record<Category, string> = {
  ACTIVITE: 'Activité',
  SOMMEIL: 'Sommeil',
  HYDRATATION: 'Hydratation',
  STRESS: 'Stress',
  NUTRITION: 'Nutrition',
}

export const STATUS_LABELS: Record<ChallengeStatus, string> = {
  OPEN: 'Ouvert',
  UPCOMING: 'À venir',
  CLOSED: 'Terminé',
}

/** « 2026-02-01 » → « 01/02 ». Jamais de `new Date()` sur une date seule (spec/architecture.md → Dates). */
export function shortDate(date: string): string {
  const [, month, day] = date.split('-')
  return `${day}/${month}`
}

export function formatTarget(challenge: Pick<Challenge, 'targetValue' | 'unit'>): string {
  return `${challenge.targetValue.toLocaleString('fr-FR')} ${challenge.unit}`
}
