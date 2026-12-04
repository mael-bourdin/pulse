import { formatDate, formatNumber } from '../challenges/format'
import type { MetricType, ProgressSummary } from './api'

/** Titres des cartes d'indicateurs (spec/features/F5-progression.md → Indicateurs). */
export const METRIC_CARDS: Record<MetricType, string> = {
  WEEKLY_ACTIVE_DAYS: 'Jours actifs',
  STREAK_DAYS: 'Série en cours',
  WELLBEING_CHECKINS: 'Check-ins bien-être',
  HYDRATION_DAYS: 'Jours objectif hydratation',
}

/** « Semaine du 9 au 15 février ». Le mois du début n'est écrit que s'il diffère. */
export function formatPeriod(period: ProgressSummary['period']): string {
  if (!period) return 'Une synthèse personnelle, simple et sans comparaison.'
  const [startDay, startMonth] = formatDate(period.start).split(' ')
  const [endDay, endMonth] = formatDate(period.end).split(' ')
  const start = startMonth === endMonth ? startDay : `${startDay} ${startMonth}`
  return `Semaine du ${start} au ${endDay} ${endMonth}`
}

/** « 1 participation active », « 2 participations actives », « aucune participation active ». */
export function count(value: number, one: string, many: string, none: string): string {
  if (value === 0) return none
  return `${formatNumber(value)} ${value > 1 ? many : one}`
}
