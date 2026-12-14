import { useEffect, useRef, useState, type FormEvent } from 'react'
import { ApiError } from '../../api/client'
import { Alert } from '../../components/Alert'
import { useSaveChallenge } from './api'
import {
  CATEGORY_LABELS,
  STATUS_LABELS,
  UNITS,
  type Category,
  type Challenge,
  type ChallengeInput,
  type ChallengeStatus,
} from './types'

type Fields = Record<keyof ChallengeInput, string>
type FieldName = keyof Fields

const EMPTY: Fields = {
  title: '',
  category: '',
  status: '',
  description: '',
  startDate: '',
  endDate: '',
  targetValue: '',
  unit: '',
}

const DATE_ORDER = 'La date de fin doit suivre la date de début.'
const REQUIRED = 'Champ obligatoire.'
const NOT_A_NUMBER = 'La valeur cible doit être un nombre supérieur à 0.'

/** « 1,5 » ou « 1.5 » → 1.5 ; `NaN` si ce n'est pas un nombre. */
function toNumber(text: string): number {
  const normalized = text.trim().replace(',', '.')
  return /^-?\d+(\.\d+)?$/.test(normalized) ? Number(normalized) : NaN
}

function fieldsOf(challenge?: Challenge): Fields {
  if (!challenge) return EMPTY
  // Seulement les champs du corps : `challengeId` serait refusé comme clé inconnue (F6-R04).
  const { title, category, status, description, startDate, endDate, targetValue, unit } = challenge
  return { title, category, status, description, startDate, endDate, targetValue: String(targetValue), unit }
}

/** Contrôles faits avant l'envoi ; l'API refait tout et reste la référence (F6-R04). */
function check(fields: Fields): Partial<Record<FieldName, string>> {
  const errors: Partial<Record<FieldName, string>> = {}
  for (const name of Object.keys(fields) as FieldName[]) {
    if (fields[name].trim() === '') errors[name] = REQUIRED
  }
  if (!errors.startDate && !errors.endDate && fields.endDate < fields.startDate) {
    errors.endDate = DATE_ORDER
  }
  if (!errors.targetValue && Number.isNaN(toNumber(fields.targetValue))) {
    errors.targetValue = NOT_A_NUMBER
  }
  return errors
}

/**
 * Panneau de création ou de modification d'un défi (F6 → Écrans). Un défi CLOSED s'ouvre en
 * lecture seule (F6-R06).
 */
export function ChallengeForm({
  challenge,
  onDone,
  onCancel,
}: {
  challenge?: Challenge
  onDone: (message: string) => void
  onCancel: () => void
}) {
  const [fields, setFields] = useState<Fields>(() => fieldsOf(challenge))
  const [errors, setErrors] = useState<Partial<Record<FieldName, string>>>({})
  // Champ à focaliser après un refus. Le focus est posé par un effet, une fois le champ rendu
  // et actif : pendant l'envoi, un champ désactivé ne peut pas le recevoir.
  const [focusField, setFocusField] = useState<{ name: FieldName }>()
  const save = useSaveChallenge()
  const heading = useRef<HTMLHeadingElement>(null)
  const alertRef = useRef<HTMLDivElement>(null)
  const readOnly = challenge?.status === 'CLOSED'
  const title = !challenge ? 'Créer un défi' : readOnly ? `Consulter ${challenge.title}` : `Modifier ${challenge.title}`

  useEffect(() => heading.current?.focus(), [])

  // Erreur sans champ du formulaire à signaler (409, 503, ou `details` sur un autre champ) : alerte.
  const generalError =
    save.error instanceof ApiError && !save.error.details.some((detail) => detail.field in EMPTY)
      ? save.error.message
      : undefined
  useEffect(() => {
    if (generalError) alertRef.current?.focus()
  }, [generalError])

  useEffect(() => {
    if (focusField) document.getElementById(`defi-${focusField.name}`)?.focus()
  }, [focusField])

  function showErrors(found: Partial<Record<FieldName, string>>) {
    setErrors(found)
    const first = Object.keys(found)[0] as FieldName | undefined
    if (first) setFocusField({ name: first })
  }

  function set(name: FieldName, value: string) {
    setFields((current) => ({ ...current, [name]: value }))
  }

  function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    if (save.isPending) return
    const found = check(fields)
    showErrors(found)
    if (Object.keys(found).length > 0) return
    const input: ChallengeInput = {
      ...fields,
      title: fields.title.trim(),
      description: fields.description.trim(),
      category: fields.category as Category,
      status: fields.status as ChallengeStatus,
      unit: fields.unit as ChallengeInput['unit'],
      targetValue: toNumber(fields.targetValue),
    }
    save.mutate(
      { challengeId: challenge?.challengeId, input },
      {
        onSuccess: () => onDone(challenge ? 'Défi modifié.' : 'Défi créé.'),
        onError: (error) => {
          if (!(error instanceof ApiError)) return
          const fromApi: Partial<Record<FieldName, string>> = {}
          for (const detail of error.details) {
            if (detail.field in EMPTY) fromApi[detail.field as FieldName] ??= detail.message
          }
          showErrors(fromApi)
        },
      },
    )
  }

  function describedBy(name: FieldName, help?: string) {
    const ids = [help, errors[name] ? `defi-${name}-erreur` : undefined].filter(Boolean)
    return ids.length > 0 ? ids.join(' ') : undefined
  }

  function error(name: FieldName) {
    return (
      errors[name] && (
        <p id={`defi-${name}-erreur`} className="field__error">
          {errors[name]}
        </p>
      )
    )
  }

  function common(name: FieldName, help?: string) {
    return {
      id: `defi-${name}`,
      value: fields[name],
      required: true,
      'aria-invalid': errors[name] ? true : undefined,
      'aria-describedby': describedBy(name, help),
    } as const
  }

  return (
    <section className="card admin-form" aria-labelledby="titre-formulaire">
      <h2 id="titre-formulaire" ref={heading} tabIndex={-1}>
        {title}
      </h2>
      {readOnly ? (
        <p className="muted">Ce défi est terminé : il est consultable mais plus modifiable.</p>
      ) : (
        <p className="muted">Tous les champs sont obligatoires.</p>
      )}
      <form noValidate onSubmit={submit}>
        <fieldset disabled={readOnly} className="admin-form__fields">
          <legend className="visually-hidden">{title}</legend>
          <div className="field admin-form__wide">
            <label htmlFor="defi-title">Titre</label>
            <input {...common('title')} maxLength={120} onChange={(e) => set('title', e.target.value)} />
            {error('title')}
          </div>
          <div className="field">
            <label htmlFor="defi-category">Catégorie</label>
            <select {...common('category')} onChange={(e) => set('category', e.target.value)}>
              <option value="">Choisir…</option>
              {Object.entries(CATEGORY_LABELS).map(([value, label]) => (
                <option key={value} value={value}>
                  {label}
                </option>
              ))}
            </select>
            {error('category')}
          </div>
          <div className="field">
            <label htmlFor="defi-status">Statut</label>
            <select {...common('status', 'defi-status-aide')} onChange={(e) => set('status', e.target.value)}>
              <option value="">Choisir…</option>
              {Object.entries(STATUS_LABELS).map(([value, label]) => (
                <option key={value} value={value}>
                  {label}
                </option>
              ))}
            </select>
            <p id="defi-status-aide" className="muted admin-form__help">
              Seuls les défis ouverts peuvent être rejoints.
            </p>
            {error('status')}
          </div>
          <div className="field admin-form__wide">
            <label htmlFor="defi-description">Description</label>
            <textarea
              {...common('description')}
              rows={3}
              maxLength={1000}
              onChange={(e) => set('description', e.target.value)}
            />
            {error('description')}
          </div>
          <div className="field">
            <label htmlFor="defi-startDate">Date de début</label>
            <input type="date" {...common('startDate')} onChange={(e) => set('startDate', e.target.value)} />
            {error('startDate')}
          </div>
          <div className="field">
            <label htmlFor="defi-endDate">Date de fin</label>
            <input type="date" {...common('endDate')} onChange={(e) => set('endDate', e.target.value)} />
            {error('endDate')}
          </div>
          <div className="field">
            <label htmlFor="defi-targetValue">Cible</label>
            <input
              type="text"
              inputMode="decimal"
              {...common('targetValue')}
              onChange={(e) => set('targetValue', e.target.value)}
            />
            {error('targetValue')}
          </div>
          <div className="field">
            <label htmlFor="defi-unit">Unité</label>
            <select {...common('unit')} onChange={(e) => set('unit', e.target.value)}>
              <option value="">Choisir…</option>
              {UNITS.map((unit) => (
                <option key={unit} value={unit}>
                  {unit}
                </option>
              ))}
            </select>
            {error('unit')}
          </div>
        </fieldset>
        <div className="admin-form__actions">
          {!readOnly && (
            <button type="submit" className="btn" aria-disabled={save.isPending || undefined}>
              {save.isPending ? 'Enregistrement…' : 'Enregistrer'}
            </button>
          )}
          <button type="button" className="btn btn--secondary" onClick={onCancel}>
            {readOnly ? 'Fermer' : 'Annuler'}
          </button>
        </div>
      </form>
      {generalError && (
        <Alert ref={alertRef} tone={save.error instanceof ApiError && save.error.status === 503 ? 'warning' : 'error'}>
          <p>{generalError}</p>
        </Alert>
      )}
    </section>
  )
}
