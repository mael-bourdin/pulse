import { type FormEvent, useEffect, useRef, useState } from 'react'
import { ApiError } from '../../api/client'
import { Alert } from '../../components/Alert'
import { TextField } from '../../components/fields'
import { THEME_LABELS } from '../preferences/labels'
import { type Goal, type GoalChange, type GoalStatus, useGoalChange } from './api'
import { formatNumber, parseNumber } from './number'

const STATUS_LABELS: Record<GoalStatus, string> = {
  ACTIVE: 'Actif',
  SUSPENDED: 'Suspendu',
  CLOSED: 'Clôturé',
}

export function GoalCard({
  goal,
  focusRequest,
  onDone,
  onEdit,
}: {
  goal: Goal
  focusRequest?: number
  onDone: (goal: Goal, change: GoalChange) => void
  onEdit: () => void
}) {
  const [value, setValue] = useState('')
  const [valueError, setValueError] = useState<string>()
  const [confirming, setConfirming] = useState(false)
  const card = useRef<HTMLElement>(null)
  const alertRef = useRef<HTMLDivElement>(null)
  const change = useGoalChange((saved, done) => {
    setValue('')
    setConfirming(false)
    onDone(saved, done)
  })
  const { goalId } = goal
  const titleId = `titre-${goalId}`
  const apiValueError =
    change.error instanceof ApiError
      ? change.error.details.find((detail) => detail.field === 'currentValue')?.message
      : undefined

  useEffect(() => {
    if (focusRequest !== undefined) card.current?.focus()
  }, [focusRequest])

  useEffect(() => {
    if (change.isError) alertRef.current?.focus()
  }, [change.isError, change.submittedAt])

  function submitProgress(event: FormEvent) {
    event.preventDefault()
    const currentValue = parseNumber(value)
    change.reset()
    setValueError(currentValue === undefined ? 'Saisissez un nombre.' : undefined)
    if (currentValue !== undefined) change.mutate({ type: 'progress', goalId, currentValue })
  }

  return (
    <article ref={card} tabIndex={-1} className="card goal" aria-labelledby={titleId}>
      <div className="goal__header">
        <h3 id={titleId}>{goal.label}</h3>
        <p className={`badge goal__status goal__status--${goal.status.toLowerCase()}`}>{STATUS_LABELS[goal.status]}</p>
      </div>
      <p className="muted">{THEME_LABELS[goal.category]}</p>
      <p>
        {formatNumber(goal.currentValue)} / {formatNumber(goal.targetValue)} {goal.unit}
      </p>
      <progress value={goal.progressPercent} max={100} aria-label={`Progression : ${goal.label}`}>
        {goal.progressPercent} %
      </progress>

      {goal.status === 'ACTIVE' && (
        <form className="goal__progress" noValidate onSubmit={submitProgress}>
          <TextField
            id={`valeur-${goalId}`}
            label="Nouvelle valeur"
            inputMode="decimal"
            autoComplete="off"
            value={value}
            error={valueError ?? apiValueError}
            onValue={setValue}
          />
          <button type="submit" className="btn" disabled={change.isPending}>
            Mettre à jour
          </button>
        </form>
      )}

      {goal.status !== 'CLOSED' && !confirming && (
        <div className="actions">
          {goal.status === 'ACTIVE' ? (
            <>
              <button type="button" className="btn btn--secondary" onClick={onEdit}>
                Modifier
              </button>
              <button
                type="button"
                className="btn btn--secondary"
                disabled={change.isPending}
                onClick={() => change.mutate({ type: 'suspend', goalId })}
              >
                Suspendre
              </button>
            </>
          ) : (
            <button
              type="button"
              className="btn btn--secondary"
              disabled={change.isPending}
              onClick={() => change.mutate({ type: 'reactivate', goalId })}
            >
              Réactiver
            </button>
          )}
          <button type="button" className="btn btn--secondary" onClick={() => setConfirming(true)}>
            Clôturer
          </button>
        </div>
      )}

      {confirming && (
        <div className="confirm">
          <p>Clôturer définitivement cet objectif ? Il ne pourra plus être modifié.</p>
          <div className="actions">
            <button
              type="button"
              className="btn"
              disabled={change.isPending}
              onClick={() => change.mutate({ type: 'close', goalId })}
            >
              Oui, clôturer
            </button>
            <button
              type="button"
              className="btn btn--secondary"
              autoFocus
              onClick={() => {
                setConfirming(false)
                card.current?.focus()
              }}
            >
              Annuler
            </button>
          </div>
        </div>
      )}

      {change.isError && !apiValueError && (
        <Alert ref={alertRef} tone="error">
          <p>{change.error.message}</p>
        </Alert>
      )}
    </article>
  )
}
