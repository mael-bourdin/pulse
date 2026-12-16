import { useMutation, useQueryClient } from '@tanstack/react-query'
import { useEffect, useRef, useState } from 'react'
import { api } from '../../api/client'
import { CATEGORY_LABELS, PARTICIPATION_LABELS, STATUS_LABELS, formatDate, formatNumber } from './format'
import type { ChallengeView } from './types'

const SUCCESS = {
  join: 'Défi rejoint. Votre participation est visible dans votre espace.',
  leave: 'Vous avez quitté le défi.',
}

/** Détail d'un défi et actions de l'utilisateur (spec/features/F4-defis.md → Écrans). */
export function ChallengeDetail({ challenge }: { challenge: ChallengeView }) {
  const [confirming, setConfirming] = useState(false)
  const [cancelled, setCancelled] = useState(false)
  const outcome = useRef<HTMLDivElement>(null)
  const queryClient = useQueryClient()
  const action = useMutation({
    mutationFn: (verb: 'join' | 'leave') =>
      api<ChallengeView>(`/me/challenges/${encodeURIComponent(challenge.challengeId)}/${verb}`, 'POST'),
    onSuccess: () => {
      setConfirming(false)
      setCancelled(false)
    },
    // Après un refus (409) aussi : l'état affiché n'est plus à jour. La progression en dépend.
    onSettled: () => queryClient.invalidateQueries({ queryKey: ['me'] }),
  })

  // Le bouton cliqué disparaît après l'action : le focus va sur le résultat (WCAG 2.4.3).
  useEffect(() => {
    if (action.isSuccess || action.isError) outcome.current?.focus()
  }, [action.isSuccess, action.isError])

  const participation = challenge.myParticipation
  const active = participation?.status === 'ACTIVE'

  return (
    <article className="card" aria-labelledby="titre-detail">
      <h2 id="titre-detail">{challenge.title}</h2>
      <p>
        <span className={`badge badge--${challenge.status.toLowerCase()}`}>{STATUS_LABELS[challenge.status]}</span>
      </p>
      <p>
        Objectif : {formatNumber(challenge.targetValue)} {challenge.unit}
      </p>
      <p>
        Période : du {formatDate(challenge.startDate)} au {formatDate(challenge.endDate)}
      </p>
      <p>Thème : {CATEGORY_LABELS[challenge.category]}</p>
      <p>{challenge.description}</p>

      {participation && (
        <section className="participation" aria-labelledby="titre-participation">
          <h3 id="titre-participation">Ma participation</h3>
          <p>Statut : {PARTICIPATION_LABELS[participation.status]}</p>
          <p>
            {formatNumber(participation.progressValue)} / {formatNumber(challenge.targetValue)} {challenge.unit}
          </p>
          <p>Inscription le {formatDate(participation.joinedAt)}</p>
          <progress
            aria-label="Ma progression sur ce défi"
            value={Math.min(participation.progressValue, challenge.targetValue)}
            max={challenge.targetValue}
          />
          <p className="muted">Seule votre progression est affichée. Aucun classement entre salariés.</p>
        </section>
      )}

      {challenge.status === 'UPCOMING' && (
        <p>Ce défi n'a pas encore commencé : l'inscription ouvrira à son lancement.</p>
      )}
      {challenge.status === 'CLOSED' && <p>Ce défi est terminé : il n'est plus possible de le rejoindre.</p>}

      {challenge.canJoin && (
        <button type="button" className="btn" disabled={action.isPending} onClick={() => action.mutate('join')}>
          {participation?.status === 'LEFT' ? 'Rejoindre à nouveau' : 'Rejoindre le défi'}
        </button>
      )}
      {active && !confirming && (
        <button
          type="button"
          className="btn btn--secondary"
          autoFocus={cancelled}
          disabled={action.isPending}
          onClick={() => setConfirming(true)}
        >
          Quitter le défi
        </button>
      )}
      {active && confirming && (
        <div className="confirm">
          <p>Quitter ce défi ? Vous pourrez le rejoindre à nouveau tant qu'il est ouvert.</p>
          <div className="actions">
            <button type="button" className="btn" disabled={action.isPending} onClick={() => action.mutate('leave')}>
              Oui, quitter
            </button>
            <button
              type="button"
              className="btn btn--secondary"
              autoFocus
              disabled={action.isPending}
              onClick={() => {
                setCancelled(true)
                setConfirming(false)
              }}
            >
              Annuler
            </button>
          </div>
        </div>
      )}

      <div ref={outcome} tabIndex={-1}>
        <p role="status">{action.isSuccess ? SUCCESS[action.variables] : ''}</p>
        {action.isError && (
          <p role="alert" className="alert alert--error">
            {action.error.message}
          </p>
        )}
      </div>
    </article>
  )
}
