import type { InputHTMLAttributes } from 'react'

export function FieldMessage({ id, error }: { id: string; error?: string }) {
  if (!error) return null
  return (
    <p id={`${id}-erreur`} className="field__error">
      {error}
    </p>
  )
}

export function SelectField<T extends string>({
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

export function TextField({
  id,
  label,
  error,
  onValue,
  ...input
}: {
  id: string
  label: string
  error?: string
  onValue: (value: string) => void
} & Omit<InputHTMLAttributes<HTMLInputElement>, 'onChange'>) {
  return (
    <div className="field">
      <label htmlFor={id}>{label}</label>
      <input
        {...input}
        id={id}
        onChange={(event) => onValue(event.target.value)}
        aria-invalid={error ? true : undefined}
        aria-describedby={error ? `${id}-erreur` : undefined}
      />
      <FieldMessage id={id} error={error} />
    </div>
  )
}
