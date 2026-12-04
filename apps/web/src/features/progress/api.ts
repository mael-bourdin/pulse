// Données de la synthèse et du tableau de bord (spec/api/endpoints.md → ProgressSummary).
// Formes écrites à la main en attendant les types générés depuis l'OpenAPI.

import { useQuery } from '@tanstack/react-query'
import { api } from '../../api/client'
import type { ChallengeView } from '../challenges/types'

export type MetricType = 'WEEKLY_ACTIVE_DAYS' | 'STREAK_DAYS' | 'WELLBEING_CHECKINS' | 'HYDRATION_DAYS'

export interface Metric {
  metricType: MetricType
  label: string
  value: number | null
  unit: string
}

export interface Goal {
  goalId: string
  label: string
  currentValue: number
  targetValue: number
  unit: string
  progressPercent: number
}

export interface ProgressSummary {
  period: { start: string; end: string } | null
  metrics: Metric[]
  goals: { active: number; suspended: number; closed: number; items: Goal[] }
  challenges: { active: number; items: ChallengeView[] }
}

export function useProgress() {
  return useQuery({ queryKey: ['me', 'progress'], queryFn: () => api<ProgressSummary>('/me/progress') })
}
