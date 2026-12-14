import { useEffect, useRef, useState } from 'react'
import { Alert } from '../components/Alert'
import { AdminPrivacy, AdminTabs } from '../features/admin/AdminTabs'
import { useAdminContents } from '../features/admin/api'
import { ContentForm } from '../features/admin/ContentForm'
import {
  CATEGORY_LABELS,
  CONTENT_STATUS_LABELS,
  CONTENT_TYPE_LABELS,
  longDate,
  type Content,
} from '../features/admin/types'
import { PageTitle } from '../layout/PageTitle'

/** Formulaire ouvert : `null` = création, un contenu = modification. */
type Editing = { content: Content | null } | undefined

/** `/admin/contenus` : contenus éditoriaux (F6-R08, SHOULD). */
export function AdminContents() {
  const contents = useAdminContents()
  const [editing, setEditing] = useState<Editing>()
  const [notice, setNotice] = useState<string>()
  const noticeRef = useRef<HTMLDivElement>(null)
  const opener = useRef<HTMLElement | null>(null)

  useEffect(() => {
    if (notice) noticeRef.current?.focus()
  }, [notice])

  // Bouton cliqué passé explicitement : Safari ne donne pas le focus à un bouton cliqué.
  function open(button: HTMLElement, content: Content | null) {
    opener.current = button
    setNotice(undefined)
    setEditing({ content })
  }

  return (
    <section aria-labelledby="titre-page">
      <PageTitle>Administration PULSE</PageTitle>

      <AdminTabs>
        <button type="button" className="btn" onClick={(event) => open(event.currentTarget, null)}>
          + Créer un contenu
        </button>
      </AdminTabs>

      {notice && (
        <Alert ref={noticeRef} tone="info">
          <p>{notice}</p>
        </Alert>
      )}

      {editing && (
        <ContentForm
          key={editing.content?.contentId ?? 'nouveau'}
          content={editing.content ?? undefined}
          onDone={(message) => {
            setEditing(undefined)
            setNotice(message)
          }}
          onCancel={() => {
            setEditing(undefined)
            opener.current?.focus()
          }}
        />
      )}

      {contents.isPending && <p role="status">Chargement des contenus…</p>}

      {contents.isError && (
        <Alert tone="error">
          <p>{contents.error.message}</p>
        </Alert>
      )}

      {contents.data?.length === 0 && (
        <div className="card empty">
          <h2>Aucun contenu</h2>
          <p>Créez le premier article, la première fiche ou le premier conseil.</p>
          <button type="button" className="btn" onClick={(event) => open(event.currentTarget, null)}>
            Créer un contenu
          </button>
        </div>
      )}

      {contents.data && contents.data.length > 0 && (
        <div className="table-scroll" role="region" aria-labelledby="legende-contenus" tabIndex={0}>
          <table className="table">
            <caption id="legende-contenus" className="visually-hidden">
              Contenus éditoriaux
            </caption>
            <thead>
              <tr>
                <th scope="col">Titre</th>
                <th scope="col">Type</th>
                <th scope="col">Thème</th>
                <th scope="col">Statut</th>
                <th scope="col">Publié le</th>
                <th scope="col">Actions</th>
              </tr>
            </thead>
            <tbody>
              {contents.data.map((content) => (
                <tr key={content.contentId}>
                  <td>{content.title}</td>
                  <td>{CONTENT_TYPE_LABELS[content.type]}</td>
                  <td>{CATEGORY_LABELS[content.category]}</td>
                  <td>
                    <span className={`status status--${content.status === 'PUBLISHED' ? 'open' : 'upcoming'}`}>
                      {CONTENT_STATUS_LABELS[content.status]}
                    </span>
                  </td>
                  <td>{content.publishedAt ? longDate(content.publishedAt) : '—'}</td>
                  <td>
                    <button
                      type="button"
                      className="btn btn--secondary btn--small"
                      aria-label={`Modifier ${content.title}`}
                      onClick={(event) => open(event.currentTarget, content)}
                    >
                      Modifier
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}

      <AdminPrivacy />
    </section>
  )
}
