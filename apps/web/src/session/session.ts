// Session côté interface (F1-R40 à R43). L'interface ne fait que refléter la session : les
// droits sont contrôlés par l'API (F1-R28), le jeton reste dans un cookie httpOnly (ADR-10).
import { useQuery, type QueryClient } from '@tanstack/react-query'
import { ApiError, api } from '../api/client'

export type Role = 'USER' | 'FUNCTIONAL_ADMIN'

/** `SessionUser` de spec/api/endpoints.md. */
export interface SessionUser {
  userId: string
  displayName: string
  email: string
  role: Role
}

/**
 * État de la session. Une indisponibilité du service (503, réseau) n'en fait pas partie :
 * c'est une erreur de la requête, qui n'est jamais présentée comme une déconnexion.
 * - `anonymous` : aucune session (première visite), page de connexion sans message ;
 * - `expired` : session terminée, page de connexion avec le bandeau ;
 * - `disabled` : compte désactivé, page de connexion avec l'alerte.
 */
export type SessionState =
  | { status: 'ok'; user: SessionUser }
  | { status: 'anonymous' }
  | { status: 'expired' }
  | { status: 'disabled' }

/** État d'une session terminée ou absente. */
export type SessionEndState = Exclude<SessionState, { status: 'ok' }>

export const SESSION_KEY = ['session'] as const

/** Clé de la mutation de connexion : ses erreurs sont affichées par la page, pas par `SessionEvents`. */
export const LOGIN_KEY = ['login'] as const

/** Page d'accueil selon le rôle (F1-R40). */
export function homeFor(role: Role): string {
  return role === 'FUNCTIONAL_ADMIN' ? '/admin' : '/'
}

/** Traduit une erreur de l'API en fin de session, si c'en est une. */
export function sessionEnd(error: unknown): SessionEndState | undefined {
  if (!(error instanceof ApiError)) return undefined
  if (error.code === 'UNAUTHENTICATED') return { status: 'anonymous' }
  if (error.code === 'SESSION_EXPIRED') return { status: 'expired' }
  if (error.code === 'ACCOUNT_DISABLED') return { status: 'disabled' }
  return undefined
}

/** `GET /session` au chargement : rétablit la session à partir du cookie (F1-R42). */
async function fetchSession(): Promise<SessionState> {
  try {
    const { user } = await api<{ user: SessionUser }>('/session')
    return { status: 'ok', user }
  } catch (error) {
    const end = sessionEnd(error)
    if (end) return end
    throw error
  }
}

export function useSession() {
  return useQuery({ queryKey: SESSION_KEY, queryFn: fetchSession, staleTime: Infinity })
}

export function setSession(queryClient: QueryClient, state: SessionState) {
  queryClient.setQueryData<SessionState>(SESSION_KEY, state)
}

/** Fin de session : oublie l'utilisateur et toutes ses données en cache, pour que le compte
 * suivant sur le même poste ne les voie jamais. */
export function endSession(queryClient: QueryClient, state: SessionEndState) {
  setSession(queryClient, state)
  queryClient.removeQueries({ predicate: (query) => query.queryKey[0] !== SESSION_KEY[0] })
}

export async function login(email: string, password: string): Promise<SessionUser> {
  const { user } = await api<{ user: SessionUser }>('/session', 'POST', { email, password })
  return user
}

/** `DELETE /session`. En cas d'échec réseau, l'interface oublie quand même l'utilisateur. */
export async function logout(queryClient: QueryClient) {
  try {
    await api<void>('/session', 'DELETE')
  } finally {
    endSession(queryClient, { status: 'anonymous' })
  }
}
