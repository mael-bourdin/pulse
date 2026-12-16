import { type FormEvent, useEffect, useRef, useState } from 'react'
import { ApiError } from '../../api/client'
import { Alert } from '../../components/Alert'
import { type Preferences, useSavePreferences } from './api'
import { FREQUENCY_LABELS, MOMENT_LABELS, THEME_LABELS } from './labels'

const DEFAULTS: Preferences = {
  themePrioritaire: 'ACTIVITE',
  notifications: false,
  frequenceRappel: 'AUCUN',
  momentPrefere: 'MATIN',
  participationDefis: false,
}

export function PreferencesForm({ saved }: { saved: Preferences | null }) {
  const [values, setValues] = useState<Preferences>(saved ?? DEFAULTS)
  const save = useSavePreferences()
  const alertRef = useRef<HTMLDivElement>(null)

  const details = save.error instanceof ApiError ? save.error.details : []
  const errorOf = (field: keyof Preferences) => details.find((detail) => detail.field === field)?.message
  const hasFieldError = details.some((detail) => detail.field in DEFAULTS)

  useEffect(() => {
    if (save.isError) alertRef.current?.focus()
  }, [save.isError, save.submittedAt])

  function change(patch: Partial<Preferences>) {
    setValues((current) => ({ ...current, ...patch }))
    if (!save.isPending) save.reset()
  }

  function submit(event: FormEvent) {
    event.preventDefault()
    save.mutate(values)
  }

  return (
    <form className="card" noValidate onSubmit={submit} aria-label="Modifier mes préférences">
      {saved === null && (
        <p>
          Vous n'avez pas encore enregistré de préférences. Vérifiez les valeurs proposées puis enregistrez-les.
        </p>
      )}
      <SelectField
        id="themePrioritaire"
        label="Thème prioritaire"
        options={THEME_LABELS}
        value={values.themePrioritaire}
        error={errorOf('themePrioritaire')}
        onChange={(themePrioritaire) => change({ themePrioritaire })}
      />
      <SelectField
        id="frequenceRappel"
        label="Fréquence de rappel"
        options={FREQUENCY_LABELS}
        value={values.frequenceRappel}
        error={errorOf('frequenceRappel')}
        onChange={(frequenceRappel) => change({ frequenceRappel })}
      />
      <SelectField
        id="momentPrefere"
        label="Moment préféré"
        options={MOMENT_LABELS}
        value={values.momentPrefere}
        error={errorOf('momentPrefere')}
        onChange={(momentPrefere) => change({ momentPrefere })}
      />
      <div className="switches">
        <SwitchField
          id="notifications"
          label="Notifications"
          checked={values.notifications}
          error={errorOf('notifications')}
          onChange={(notifications) => change({ notifications })}
        />
        <SwitchField
          id="participationDefis"
          label="Participer aux défis"
          checked={values.participationDefis}
          error={errorOf('participationDefis')}
          onChange={(participationDefis) => change({ participationDefis })}
        />
      </div>
      <button type="submit" className="btn" disabled={save.isPending}>
        {save.isPending ? 'Enregistrement…' : 'Enregistrer les modifications'}
      </button>
      <p role="status" aria-live="polite" className="form-status">
        {save.isSuccess ? 'Vos préférences ont été enregistrées.' : ''}
      </p>
      {save.isError && !hasFieldError && (
        <Alert ref={alertRef} tone="error">
          <p>{save.error.message}</p>
        </Alert>
      )}
    </form>
  )
}

function SelectField<T extends string>({
  id,
  label,
  options,
  value,
  error,
  onChange,
}: {
  id: string
  label: string
  options: Record<T, string>
  value: T
  error?: string
  onChange: (value: T) => void
}) {
  return (
    <div className="field">
      <label htmlFor={id}>{label}</label>
      <select
        id={id}
        value={value}
        onChange={(event) => onChange(event.target.value as T)}
        aria-invalid={error ? true : undefined}
        aria-describedby={error ? `${id}-erreur` : undefined}
      >
        {(Object.entries(options) as [T, string][]).map(([option, text]) => (
          <option key={option} value={option}>
            {text}
          </option>
        ))}
      </select>
      <FieldMessage id={id} error={error} />
    </div>
  )
}

function SwitchField({
  id,
  label,
  checked,
  error,
  onChange,
}: {
  id: string
  label: string
  checked: boolean
  error?: string
  onChange: (checked: boolean) => void
}) {
  return (
    <div>
      <label htmlFor={id} className="switch">
        {label}
        <input
          id={id}
          type="checkbox"
          role="switch"
          checked={checked}
          onChange={(event) => onChange(event.target.checked)}
          aria-invalid={error ? true : undefined}
          aria-describedby={error ? `${id}-erreur` : undefined}
        />
      </label>
      <FieldMessage id={id} error={error} />
    </div>
  )
}

function FieldMessage({ id, error }: { id: string; error?: string }) {
  if (!error) return null
  return (
    <p id={`${id}-erreur`} className="field__error">
      {error}
    </p>
  )
}
