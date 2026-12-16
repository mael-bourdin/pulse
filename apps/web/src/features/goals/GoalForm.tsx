import { type FormEvent, useEffect, useRef, useState } from 'react'
import { ApiError } from '../../api/client'
import { Alert } from '../../components/Alert'
import { SelectField, TextField } from '../../components/fields'
import type { Theme } from '../preferences/api'
import { THEME_LABELS } from '../preferences/labels'
import { type Goal, type GoalChange, UNITS, type Unit, useGoalChange } from './api'
import { parseNumber } from './number'

const UNIT_OPTIONS = Object.fromEntries(UNITS.map((unit) => [unit, unit])) as Record<Unit, string>

type Field = 'label' | 'category' | 'targetValue' | 'unit' | 'endDate'
type Errors = Partial<Record<Field, string>>

export function GoalForm({
  goal,
  onDone,
  onCancel,
}: {
  goal?: Goal
  onDone: (goal: Goal, change: GoalChange) => void
  onCancel: () => void
}) {
  const [label, setLabel] = useState(goal?.label ?? '')
  const [category, setCategory] = useState<Theme>(goal?.category ?? 'ACTIVITE')
  const [target, setTarget] = useState(goal ? String(goal.targetValue).replace('.', ',') : '')
  const [unit, setUnit] = useState<Unit>(goal?.unit ?? 'min/jour')
  const [endDate, setEndDate] = useState(goal?.endDate ?? '')
  const [localErrors, setLocalErrors] = useState<Errors>({})
  const save = useGoalChange(onDone)
  const title = useRef<HTMLHeadingElement>(null)
  const alertRef = useRef<HTMLDivElement>(null)

  const details = save.error instanceof ApiError ? save.error.details : []
  const errors: Errors = {
    ...Object.fromEntries(details.map((detail) => [detail.field, detail.message])),
    ...localErrors,
  }

  useEffect(() => {
    title.current?.focus()
  }, [])

  useEffect(() => {
    if (save.isError) alertRef.current?.focus()
  }, [save.isError, save.submittedAt])

  function submit(event: FormEvent) {
    event.preventDefault()
    const targetValue = parseNumber(target)
    const found: Errors = {}
    if (!label.trim()) found.label = 'Le libellé est obligatoire.'
    if (targetValue === undefined) found.targetValue = 'La valeur cible doit être un nombre supérieur à 0.'
    setLocalErrors(found)
    save.reset()
    if (found.label || targetValue === undefined) return
    const input = { label, category, targetValue, unit, endDate: endDate || null }
    save.mutate(goal ? { type: 'edit', goalId: goal.goalId, input } : { type: 'create', input })
  }

  return (
    <form className="card goal-form" noValidate onSubmit={submit} aria-labelledby="titre-formulaire">
      <h2 id="titre-formulaire" ref={title} tabIndex={-1}>
        {goal ? 'Modifier un objectif' : 'Créer un objectif'}
      </h2>
      <p className="muted">Les champs marqués * sont obligatoires.</p>
      <TextField id="label" label="Libellé *" required maxLength={120} value={label} error={errors.label} onValue={setLabel} />
      <SelectField
        id="category"
        label="Catégorie *"
        options={THEME_LABELS}
        value={category}
        error={errors.category}
        onChange={setCategory}
      />
      <TextField
        id="targetValue"
        label="Valeur cible *"
        required
        inputMode="decimal"
        autoComplete="off"
        value={target}
        error={errors.targetValue}
        onValue={setTarget}
      />
      <SelectField id="unit" label="Unité *" options={UNIT_OPTIONS} value={unit} error={errors.unit} onChange={setUnit} />
      <TextField
        id="endDate"
        label="Date de fin (facultative)"
        type="date"
        value={endDate}
        error={errors.endDate}
        onValue={setEndDate}
      />
      <div className="actions">
        <button type="submit" className="btn" disabled={save.isPending}>
          {save.isPending ? 'Enregistrement…' : 'Enregistrer'}
        </button>
        <button type="button" className="btn btn--secondary" onClick={onCancel}>
          Annuler
        </button>
      </div>
      {save.isError && details.length === 0 && (
        <Alert ref={alertRef} tone="error">
          <p>{save.error.message}</p>
        </Alert>
      )}
    </form>
  )
}
