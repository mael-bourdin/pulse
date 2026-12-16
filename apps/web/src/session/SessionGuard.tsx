import { useQueryClient } from '@tanstack/react-query'
import { useEffect } from 'react'
import { Navigate, Outlet, useNavigate } from 'react-router'
import { ApiError } from '../api/client'
import { Alert } from '../components/Alert'
import { PageTitle } from '../layout/PageTitle'
import { Shell } from '../layout/Shell'
import { LOGIN_KEY, type Role, type SessionState, SESSION_KEY, endSession, homeFor, sessionEnd, useSession } from './session'

/** Raison affichée sur la page de connexion (F1-R42, F1-R43). */
export type LoginReason = 'expired' | 'disabled'

/**
 * Garde de route (F1-R41) : sans session → `/connexion` ; mauvais rôle → `/acces-refuse`.
 * Confort d'affichage seulement : l'API reste le vrai contrôle (F1-R28).
 */
export function RequireSession({ role }: { role: Role }) {
  const session = useSession()

  if (session.isPending) {
    return (
      <Shell>
        <p role="status" className="muted">
          Chargement…
        </p>
      </Shell>
    )
  }
  if (session.isError) {
    // 503 ou réseau : alerte, sans déconnecter (F1-R43).
    return (
      <Shell>
        <PageTitle>Service momentanément indisponible</PageTitle>
        <Alert tone="warning">
          <p>Le service de connexion est momentanément indisponible. Réessayez dans quelques instants.</p>
          <button type="button" className="btn btn--secondary" onClick={() => void session.refetch()}>
            Réessayer
          </button>
        </Alert>
      </Shell>
    )
  }

  const state = session.data
  switch (state.status) {
    case 'anonymous':
      return <Navigate to="/connexion" replace />
    case 'expired':
    case 'disabled':
      return <Navigate to="/connexion" replace state={{ reason: state.status } satisfies { reason: LoginReason }} />
    case 'ok':
      if (state.user.role !== role) return <Navigate to="/acces-refuse" replace />
      return <Outlet />
  }
}

/**
 * Réagit aux erreurs de toutes les requêtes, d'après leur `code` et jamais le seul statut
 * (F1-R43) : un 401 en cours de session → page de connexion avec le bandeau ; 403
 * `ACCOUNT_DISABLED` → l'utilisateur est oublié ; 403 `FORBIDDEN` → `/acces-refuse`, sans
 * déconnecter. Les 503 sont affichés par l'écran concerné.
 */
export function SessionEvents() {
  const queryClient = useQueryClient()
  const navigate = useNavigate()

  useEffect(() => {
    function onError(error: unknown, queryKey?: readonly unknown[]) {
      // La requête de session gère elle-même ses erreurs (fetchSession).
      if (queryKey?.[0] === SESSION_KEY[0]) return
      const end = sessionEnd(error)
      if (end) {
        const current = queryClient.getQueryData<SessionState>(SESSION_KEY)
        // Une fois la session ouverte, tout 401 vaut une expiration (F1-R43).
        endSession(queryClient, end.status === 'anonymous' && current?.status === 'ok' ? { status: 'expired' } : end)
        return
      }
      if (error instanceof ApiError && error.code === 'FORBIDDEN') {
        void navigate('/acces-refuse')
      }
    }

    const queries = queryClient.getQueryCache().subscribe((event) => {
      if (event.type === 'updated' && event.action.type === 'error') {
        onError(event.action.error, event.query.queryKey)
      }
    })
    const mutations = queryClient.getMutationCache().subscribe((event) => {
      // Une connexion refusée n'est pas une fin de session : la page l'affiche elle-même.
      const isLogin = event.mutation?.options.mutationKey?.[0] === LOGIN_KEY[0]
      if (event.type === 'updated' && event.action.type === 'error' && !isLogin) {
        onError(event.action.error)
      }
    })
    return () => {
      queries()
      mutations()
    }
  }, [queryClient, navigate])

  return null
}

/** Redirige vers l'espace du rôle si la session est déjà ouverte. */
export function useRedirectIfLoggedIn() {
  const session = useSession()
  return session.data?.status === 'ok' ? homeFor(session.data.user.role) : undefined
}
