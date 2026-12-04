import { useMutation, useQueryClient } from '@tanstack/react-query'
import { useState } from 'react'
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
  const queryClient = useQueryClient()
  const action = useMutation({
    mutationFn: (verb: 'join' | 'leave') =>
      api<ChallengeView>(`/me/challenges/${encodeURIComponent(challenge.challengeId)}/${verb}`, 'POST'),
    onSuccess: () => setConfirming(false),
    // Après un refus (409) aussi : l'état affiché n'est plus à jour. La progression en dépend.
    onSettled: () => queryClient.invalidateQueries({ queryKey: ['me'] }),
  })

  const participation = challenge.myParticipation
  const active = participation?.status === 'ACTIVE'

  return (
    <article className="card" aria-labelledby="titre-detail">
      <h2 id="titre-detail">{challenge.title}</h2>
      <p>
        <span className="badge">{STATUS_LABELS[challenge.status]}</span>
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
        <button type="button" className="button" disabled={action.isPending} onClick={() => action.mutate('join')}>
          {participation?.status === 'LEFT' ? 'Rejoindre à nouveau' : 'Rejoindre le défi'}
        </button>
      )}
      {active && !confirming && (
        <button type="button" className="button button--secondary" onClick={() => setConfirming(true)}>
          Quitter le défi
        </button>
      )}
      {active && confirming && (
        <div className="confirm">
          <p>Quitter ce défi ? Vous pourrez le rejoindre à nouveau tant qu'il est ouvert.</p>
          <button
            type="button"
            className="button"
            autoFocus
            disabled={action.isPending}
            onClick={() => action.mutate('leave')}
          >
            Oui, quitter
          </button>
          <button type="button" className="button button--secondary" onClick={() => setConfirming(false)}>
            Annuler
          </button>
        </div>
      )}

      <p role="status">{action.isSuccess ? SUCCESS[action.variables] : ''}</p>
      {action.isError && (
        <p role="alert" className="alert">
          {action.error.message}
        </p>
      )}
    </article>
  )
}
