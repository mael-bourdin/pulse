import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { api } from '../../api/client'

export type Theme = 'ACTIVITE' | 'SOMMEIL' | 'HYDRATATION' | 'STRESS' | 'NUTRITION'
export type ReminderFrequency = 'QUOTIDIEN' | 'HEBDOMADAIRE' | 'AUCUN'
export type PreferredMoment = 'MATIN' | 'MIDI' | 'SOIR'

export interface Preferences {
  themePrioritaire: Theme
  notifications: boolean
  frequenceRappel: ReminderFrequency
  momentPrefere: PreferredMoment
  participationDefis: boolean
}

const PREFERENCES_KEY = ['me', 'preferences'] as const

export function usePreferences() {
  return useQuery({ queryKey: PREFERENCES_KEY, queryFn: () => api<Preferences>('/me/preferences') })
}

export function useSavePreferences() {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: (preferences: Preferences) => api<Preferences>('/me/preferences', 'PUT', preferences),
    onSuccess: (saved) => queryClient.setQueryData(PREFERENCES_KEY, saved),
  })
}
