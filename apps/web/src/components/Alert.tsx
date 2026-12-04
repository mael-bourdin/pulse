import type { ReactNode, Ref } from 'react'

/**
 * Message d'erreur ou d'information. `role="alert"` pour une erreur (annoncée tout de
 * suite), `role="status"` pour une information. Le ton `warning` distingue une
 * indisponibilité d'un refus (UX p.4).
 */
export function Alert({
  tone,
  title,
  children,
  ref,
}: {
  tone: 'error' | 'warning' | 'info'
  title?: string
  children: ReactNode
  ref?: Ref<HTMLDivElement>
}) {
  return (
    <div ref={ref} tabIndex={-1} role={tone === 'info' ? 'status' : 'alert'} className={`alert alert--${tone}`}>
      {title && <p className="alert__title">{title}</p>}
      {children}
    </div>
  )
}
