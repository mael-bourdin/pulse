import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { api } from '../../api/client'
import type { Challenge, ChallengeInput, Content, ContentInput } from './types'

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

const CONTENTS = ['admin', 'contents'] as const

/** `GET /admin/contents` (F6-R08). */
export function useAdminContents() {
  return useQuery({ queryKey: CONTENTS, queryFn: () => api<Content[]>('/admin/contents') })
}

/** Création (`POST`) ou modification (`PUT /{contentId}`) d'un contenu (F6-R08). */
export function useSaveContent() {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: ({ contentId, input }: { contentId?: string; input: ContentInput }) =>
      contentId
        ? api<Content>(`/admin/contents/${encodeURIComponent(contentId)}`, 'PUT', input)
        : api<Content>('/admin/contents', 'POST', input),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: CONTENTS }),
  })
}
