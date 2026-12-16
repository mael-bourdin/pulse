import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { api } from '../../api/client'
import type { Theme } from '../preferences/api'

export type GoalStatus = 'ACTIVE' | 'SUSPENDED' | 'CLOSED'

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

export interface Goal {
  goalId: string
  label: string
  category: Theme
  targetValue: number
  currentValue: number
  unit: Unit
  status: GoalStatus
  startDate: string
  endDate: string | null
  progressPercent: number
}

export interface GoalInput {
  label: string
  category: Theme
  targetValue: number
  unit: Unit
  endDate: string | null
}

export type GoalChange =
  | { type: 'create'; input: GoalInput }
  | { type: 'edit'; goalId: string; input: GoalInput }
  | { type: 'progress'; goalId: string; currentValue: number }
  | { type: 'suspend' | 'reactivate' | 'close'; goalId: string }

const GOALS_KEY = ['me', 'goals'] as const

function send(change: GoalChange): Promise<Goal> {
  if (change.type === 'create') return api<Goal>('/me/goals', 'POST', change.input)
  const path = `/me/goals/${encodeURIComponent(change.goalId)}`
  switch (change.type) {
    case 'edit':
      return api<Goal>(path, 'PATCH', change.input)
    case 'progress':
      return api<Goal>(`${path}/progress`, 'PUT', { currentValue: change.currentValue })
    default:
      return api<Goal>(`${path}/${change.type}`, 'POST')
  }
}

export function useGoals() {
  return useQuery({ queryKey: GOALS_KEY, queryFn: () => api<Goal[]>('/me/goals') })
}

export function useGoalChange(onDone: (goal: Goal, change: GoalChange) => void) {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: send,
    onSuccess: (saved, change) => {
      queryClient.setQueryData<Goal[]>(GOALS_KEY, (goals = []) =>
        change.type === 'create'
          ? [...goals, saved]
          : goals.map((goal) => (goal.goalId === saved.goalId ? saved : goal)),
      )
      onDone(saved, change)
    },
    onSettled: () => queryClient.invalidateQueries({ queryKey: ['me'] }),
  })
}
