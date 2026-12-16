import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { api } from '../../api/client'
import type { Challenge, ChallengeInput } from './types'

const KEY = ['admin', 'challenges'] as const

/** `GET /admin/challenges` (F6-R02). */
export function useAdminChallenges() {
  return useQuery({ queryKey: KEY, queryFn: () => api<Challenge[]>('/admin/challenges') })
}

/** Création (`POST`, sans identifiant) ou modification (`PUT /{challengeId}`), F6-R03 et F6-R05. */
export function useSaveChallenge() {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: ({ challengeId, input }: { challengeId?: string; input: ChallengeInput }) =>
      challengeId
        ? api<Challenge>(`/admin/challenges/${encodeURIComponent(challengeId)}`, 'PUT', input)
        : api<Challenge>('/admin/challenges', 'POST', input),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: KEY }),
  })
}
