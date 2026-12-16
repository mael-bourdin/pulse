import { useQuery } from '@tanstack/react-query'
import { Link } from 'react-router'
import { ApiError, api } from '../api/client'
import { CATEGORY_LABELS } from '../features/challenges/format'
import type { Category } from '../features/challenges/types'
import { useProgress } from '../features/progress/api'
import { count } from '../features/progress/format'
import { PageTitle } from '../layout/PageTitle'

interface Preferences {
  themePrioritaire: Category
  frequenceRappel: 'QUOTIDIEN' | 'HEBDOMADAIRE' | 'AUCUN'
  momentPrefere: 'MATIN' | 'MIDI' | 'SOIR'
}

const MOMENTS = { MATIN: 'le matin', MIDI: 'le midi', SOIR: 'le soir' }

function preferencesText(preferences: Preferences): string {
  const theme =
    preferences.themePrioritaire === 'STRESS' ? 'Gestion du stress' : CATEGORY_LABELS[preferences.themePrioritaire]
  const reminder =
    preferences.frequenceRappel === 'AUCUN' ? 'aucun rappel' : `rappels ${MOMENTS[preferences.momentPrefere]}`
  return `${theme}, ${reminder}`
}

/** `/` : tableau de bord de l'espace personnel (UX p.5). */
export function Dashboard() {
  // Clé distincte de `['session']`, que la garde de session (F1-R41) remplit sous une autre forme.
  const session = useQuery({
    queryKey: ['me', 'session'],
    queryFn: () => api<{ user: { displayName: string } }>('/session'),
  })
  const progress = useProgress()
  const preferences = useQuery({
    queryKey: ['me', 'preferences'],
    queryFn: () => api<Preferences>('/me/preferences'),
  })

  // Le titre attend la session : il ne change pas sous les yeux, ni sous le lecteur d'écran.
  if (session.isPending) return <p role="status">Chargement de votre espace…</p>

  const firstName = session.data?.user.displayName.split(' ')[0]
  // Un 404 signifie « aucune préférence enregistrée » (F2-R07), ce n'est pas une panne.
  const noPreferences = preferences.error instanceof ApiError && preferences.error.code === 'NOT_FOUND'
  const failure = progress.error ?? (noPreferences ? null : preferences.error)
  const streak = progress.data?.metrics.find((metric) => metric.metricType === 'STREAK_DAYS')?.value

  return (
    <section aria-labelledby="titre-page">
      <PageTitle>{firstName ? `Bonjour ${firstName}` : 'Bonjour'}</PageTitle>
      <p>Voici un aperçu de votre espace personnel.</p>

      {(progress.isPending || preferences.isPending) && <p role="status">Chargement de votre espace…</p>}
      {failure && (
        <div role="alert" className="alert">
          <p>{failure.message}</p>
          <button
            type="button"
            className="button button--secondary"
            onClick={() => {
              void progress.refetch()
              void preferences.refetch()
            }}
          >
            Réessayer
          </button>
        </div>
      )}

      <ul className="tiles">
        {progress.data && (
          <>
            <Tile
              title="Objectifs"
              value={count(progress.data.goals.active, 'actif', 'actifs', 'aucun actif')}
              to="/objectifs"
              link="Voir mes objectifs"
            />
            <Tile
              title="Défis"
              value={count(
                progress.data.challenges.active,
                'participation active',
                'participations actives',
                'aucune participation active',
              )}
              to="/defis"
              link="Découvrir les défis"
            />
            <Tile
              title="Progression"
              value={
                streak == null
                  ? 'pas encore de donnée'
                  : count(streak, 'jour de suivi', 'jours de suivi', 'aucun jour de suivi')
              }
              to="/progression"
              link="Voir ma progression"
            />
          </>
        )}
        {(preferences.data || noPreferences) && (
          <Tile
            title="Préférences"
            value={preferences.data ? preferencesText(preferences.data) : 'aucune enregistrée'}
            to="/preferences"
            link="Modifier mes préférences"
          />
        )}
      </ul>

      <p className="muted">
        Votre espace est personnel : vos objectifs, défis et progression ne sont jamais visibles par votre employeur.
      </p>
    </section>
  )
}

function Tile({ title, value, to, link }: { title: string; value: string; to: string; link: string }) {
  return (
    <li className="card">
      <h2 className="tile-title">{title}</h2>
      <p className="tile-value">{value}</p>
      <Link to={to} className="tile-link">
        {link}
      </Link>
    </li>
  )
}
