import { useRef, useState } from 'react'
import { Alert } from '../components/Alert'
import { GoalCard } from '../features/goals/GoalCard'
import { GoalForm } from '../features/goals/GoalForm'
import { type Goal, type GoalChange, useGoals } from '../features/goals/api'
import { PageTitle } from '../layout/PageTitle'

const DONE: Record<GoalChange['type'], string> = {
  create: 'Objectif créé.',
  edit: 'Objectif modifié.',
  progress: 'Progression mise à jour.',
  suspend: 'Objectif suspendu.',
  reactivate: 'Objectif réactivé.',
  close: 'Objectif clôturé.',
}

export function GoalsPage() {
  const query = useGoals()
  const [panel, setPanel] = useState<'new' | Goal>()
  const [notice, setNotice] = useState('')
  const [focus, setFocus] = useState({ goalId: '', request: 0 })
  const newButton = useRef<HTMLButtonElement>(null)

  const open = query.data?.filter((goal) => goal.status !== 'CLOSED') ?? []
  const closed = query.data?.filter((goal) => goal.status === 'CLOSED') ?? []

  function focusCard(goalId: string) {
    setFocus(({ request }) => ({ goalId, request: request + 1 }))
  }

  function done(goal: Goal, change: GoalChange) {
    const fromPanel = change.type === 'create' || change.type === 'edit'
    if (fromPanel || (typeof panel === 'object' && panel.goalId === goal.goalId)) setPanel(undefined)
    setNotice(DONE[change.type])
    focusCard(goal.goalId)
  }

  function openPanel(next: 'new' | Goal) {
    setNotice('')
    setPanel(next)
  }

  function cancel() {
    if (typeof panel === 'object') focusCard(panel.goalId)
    else newButton.current?.focus()
    setPanel(undefined)
  }

  const card = (goal: Goal) => (
    <li key={goal.goalId}>
      <GoalCard
        goal={goal}
        focusRequest={focus.goalId === goal.goalId ? focus.request : undefined}
        onDone={done}
        onEdit={() => openPanel(goal)}
      />
    </li>
  )

  return (
    <section aria-labelledby="titre-page">
      <div className="page-header">
        <PageTitle>Mes objectifs</PageTitle>
        <button ref={newButton} type="button" className="btn" onClick={() => openPanel('new')}>
          + Nouvel objectif
        </button>
      </div>
      <p role="status" className="form-status">
        {notice}
      </p>

      {query.isPending && <p role="status">Chargement de vos objectifs…</p>}
      {query.isError && !query.data && (
        <Alert tone="error">
          <p>{query.error.message}</p>
          <button type="button" className="btn btn--secondary" onClick={() => void query.refetch()}>
            Réessayer
          </button>
        </Alert>
      )}

      {query.data && (
        <div className={panel ? 'goals goals--panel' : 'goals'}>
          {panel && (
            <GoalForm
              key={panel === 'new' ? 'new' : panel.goalId}
              goal={panel === 'new' ? undefined : panel}
              onDone={done}
              onCancel={cancel}
            />
          )}
          <div className="goals__lists">
            {open.length > 0 ? (
              <>
                <h2>Objectifs en cours</h2>
                <ul className="goal-list">{open.map(card)}</ul>
              </>
            ) : (
              <div className="card">
                <h2>Aucun objectif actif</h2>
                <p>Fixez-vous un premier cap simple, par exemple quelques minutes de marche par jour.</p>
                <button type="button" className="btn" onClick={() => openPanel('new')}>
                  Créer un objectif
                </button>
              </div>
            )}
            {closed.length > 0 && (
              <>
                <h2>Objectifs clôturés</h2>
                <ul className="goal-list">{closed.map(card)}</ul>
              </>
            )}
          </div>
        </div>
      )}
    </section>
  )
}
