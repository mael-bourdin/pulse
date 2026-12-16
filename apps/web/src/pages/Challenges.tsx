import { useQuery } from '@tanstack/react-query'
import { useEffect, useRef } from 'react'
import { Link, useParams } from 'react-router'
import { api } from '../api/client'
import { ChallengeDetail } from '../features/challenges/ChallengeDetail'
import { CATEGORY_LABELS, STATUS_LABELS } from '../features/challenges/format'
import type { ChallengeStatus, ChallengeView } from '../features/challenges/types'
import { PageTitle } from '../layout/PageTitle'

const ORDER: Record<ChallengeStatus, number> = { OPEN: 0, UPCOMING: 1, CLOSED: 2 }

/** `/defis` et `/defis/{challengeId}` : liste à gauche, détail à droite (UX p.8). */
export function Challenges() {
  const { challengeId } = useParams()
  const query = useQuery({
    queryKey: ['me', 'challenges'],
    queryFn: () => api<ChallengeView[]>('/me/challenges'),
  })

  const challenges = [...(query.data ?? [])].sort((a, b) => ORDER[a.status] - ORDER[b.status])
  const selected = challengeId ? challenges.find((c) => c.challengeId === challengeId) : challenges[0]

  // Sur mobile, le détail est sous la liste : on l'amène à l'écran après un choix.
  const detail = useRef<HTMLDivElement>(null)
  const loaded = query.data !== undefined
  useEffect(() => {
    if (challengeId && loaded && window.matchMedia('(max-width: 820px)').matches) {
      detail.current?.scrollIntoView({ block: 'start' })
    }
  }, [challengeId, loaded])

  return (
    <section aria-labelledby="titre-page">
      <PageTitle>Défis disponibles</PageTitle>
      <p>La participation est toujours volontaire. Vous pouvez quitter un défi à tout moment.</p>

      {query.isPending && <p role="status">Chargement des défis…</p>}
      {/* Avec des données déjà affichées, l'erreur d'une action est dite dans le détail : une seule alerte. */}
      {query.isError && !query.data && (
        <div role="alert" className="alert alert--error">
          <p>{query.error.message}</p>
          <button type="button" className="button button--secondary" onClick={() => void query.refetch()}>
            Réessayer
          </button>
        </div>
      )}
      {query.data?.length === 0 && (
        <>
          <h2>Aucun défi pour le moment</h2>
          <p>De nouveaux défis seront proposés prochainement.</p>
        </>
      )}

      {challenges.length > 0 && (
        <div className="master-detail">
          <ul className="card-list" aria-label="Liste des défis">
            {challenges.map((challenge) => (
              <li key={challenge.challengeId}>
                <Link
                  to={`/defis/${challenge.challengeId}`}
                  className="card card--link"
                  aria-current={challenge === selected ? 'true' : undefined}
                >
                  <strong>{challenge.title}</strong>
                  <span>{CATEGORY_LABELS[challenge.category]}</span>
                  <span className={`badge badge--${challenge.status.toLowerCase()}`}>{STATUS_LABELS[challenge.status]}</span>
                  {challenge.myParticipation?.status === 'ACTIVE' && <span>Vous participez</span>}
                </Link>
              </li>
            ))}
          </ul>
          <div ref={detail} aria-live="polite">
            {selected ? <ChallengeDetail key={selected.challengeId} challenge={selected} /> : <p>Élément introuvable.</p>}
          </div>
        </div>
      )}
    </section>
  )
}
