import { useEffect, useRef, useState, type FormEvent } from 'react'
import { ApiError } from '../../api/client'
import { Alert } from '../../components/Alert'
import { useSaveContent } from './api'
import {
  CATEGORY_LABELS,
  CONTENT_STATUS_LABELS,
  CONTENT_TYPE_LABELS,
  type Category,
  type Content,
  type ContentStatus,
  type ContentType,
} from './types'

type FieldName = 'title' | 'type' | 'category' | 'status'
type Fields = Record<FieldName, string>

const EMPTY: Fields = { title: '', type: '', category: '', status: '' }
const REQUIRED = 'Champ obligatoire.'

function fieldsOf(content?: Content): Fields {
  if (!content) return EMPTY
  const { title, type, category, status } = content
  return { title, type, category, status }
}

const SELECTS: { name: Exclude<FieldName, 'title'>; label: string; options: Record<string, string> }[] = [
  { name: 'type', label: 'Type', options: CONTENT_TYPE_LABELS },
  { name: 'category', label: 'Thème', options: CATEGORY_LABELS },
  { name: 'status', label: 'Statut', options: CONTENT_STATUS_LABELS },
]

/** Panneau de création ou de modification d'un contenu (F6-R08, écran `/admin/contenus`). */
export function ContentForm({
  content,
  onDone,
  onCancel,
}: {
  content?: Content
  onDone: (message: string) => void
  onCancel: () => void
}) {
  const [fields, setFields] = useState<Fields>(() => fieldsOf(content))
  const [errors, setErrors] = useState<Partial<Record<FieldName, string>>>({})
  const [focusField, setFocusField] = useState<{ name: FieldName }>()
  const save = useSaveContent()
  const heading = useRef<HTMLHeadingElement>(null)
  const alertRef = useRef<HTMLDivElement>(null)
  const title = content ? `Modifier ${content.title}` : 'Créer un contenu'

  useEffect(() => heading.current?.focus(), [])
  useEffect(() => {
    if (focusField) document.getElementById(`contenu-${focusField.name}`)?.focus()
  }, [focusField])

  const generalError =
    save.error instanceof ApiError && !save.error.details.some((detail) => detail.field in EMPTY)
      ? save.error.message
      : undefined
  useEffect(() => {
    if (generalError) alertRef.current?.focus()
  }, [generalError])

  function showErrors(found: Partial<Record<FieldName, string>>) {
    setErrors(found)
    const first = Object.keys(found)[0] as FieldName | undefined
    if (first) setFocusField({ name: first })
  }

  function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    if (save.isPending) return
    const found: Partial<Record<FieldName, string>> = {}
    for (const name of Object.keys(fields) as FieldName[]) {
      if (fields[name].trim() === '') found[name] = REQUIRED
    }
    showErrors(found)
    if (Object.keys(found).length > 0) return
    const input = {
      title: fields.title.trim(),
      type: fields.type as ContentType,
      category: fields.category as Category,
      status: fields.status as ContentStatus,
    }
    save.mutate(
      { contentId: content?.contentId, input },
      {
        onSuccess: () => onDone(content ? 'Contenu modifié.' : 'Contenu créé.'),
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

  function common(name: FieldName, help?: string) {
    const described = [help, errors[name] ? `contenu-${name}-erreur` : undefined].filter(Boolean)
    return {
      id: `contenu-${name}`,
      value: fields[name],
      required: true,
      'aria-invalid': errors[name] ? true : undefined,
      'aria-describedby': described.length > 0 ? described.join(' ') : undefined,
      onChange: (event: { target: { value: string } }) =>
        setFields((current) => ({ ...current, [name]: event.target.value })),
    } as const
  }

  function error(name: FieldName) {
    return (
      errors[name] && (
        <p id={`contenu-${name}-erreur`} className="field__error">
          {errors[name]}
        </p>
      )
    )
  }

  return (
    <section className="card admin-form" aria-labelledby="titre-formulaire">
      <h2 id="titre-formulaire" ref={heading} tabIndex={-1}>
        {title}
      </h2>
      <p className="muted">Tous les champs sont obligatoires.</p>
      <form noValidate onSubmit={submit}>
        <fieldset className="admin-form__fields">
          <legend className="visually-hidden">{title}</legend>
          <div className="field admin-form__wide">
            <label htmlFor="contenu-title">Titre</label>
            <input {...common('title')} maxLength={160} />
            {error('title')}
          </div>
          {SELECTS.map(({ name, label, options }) => (
            <div className="field" key={name}>
              <label htmlFor={`contenu-${name}`}>{label}</label>
              <select {...common(name, name === 'status' ? 'contenu-status-aide' : undefined)}>
                <option value="">Choisir…</option>
                {Object.entries(options).map(([value, text]) => (
                  <option key={value} value={value}>
                    {text}
                  </option>
                ))}
              </select>
              {name === 'status' && (
                <p id="contenu-status-aide" className="muted admin-form__help">
                  Un brouillon n'est pas visible des utilisateurs.
                </p>
              )}
              {error(name)}
            </div>
          ))}
        </fieldset>
        <div className="admin-form__actions">
          <button type="submit" className="btn" aria-disabled={save.isPending || undefined}>
            {save.isPending ? 'Enregistrement…' : 'Enregistrer'}
          </button>
          <button type="button" className="btn btn--secondary" onClick={onCancel}>
            Annuler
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
