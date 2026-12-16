import { useEffect, useRef, useState } from 'react'
import { NavLink } from 'react-router'
import { Alert } from '../components/Alert'
import { useAdminChallenges } from '../features/admin/api'
import { ChallengeForm } from '../features/admin/ChallengeForm'
import { CATEGORY_LABELS, STATUS_LABELS, formatTarget, shortDate, type Challenge } from '../features/admin/types'
import { PageTitle } from '../layout/PageTitle'

/** Formulaire ouvert : `null` = création, un défi = modification ou consultation. */
type Editing = { challenge: Challenge | null } | undefined

/** `/admin` : défis de l'administration fonctionnelle (F6 → Écrans, UX p.10). */
export function AdminChallenges() {
  const challenges = useAdminChallenges()
  const [editing, setEditing] = useState<Editing>()
  const [notice, setNotice] = useState<string>()
  const noticeRef = useRef<HTMLDivElement>(null)
  // Bouton qui a ouvert le panneau : il reprend le focus à l'annulation (clavier).
  const opener = useRef<HTMLElement | null>(null)

  useEffect(() => {
    if (notice) noticeRef.current?.focus()
  }, [notice])

  // Le bouton cliqué est passé explicitement : Safari ne donne pas le focus à un bouton
  // cliqué, donc `document.activeElement` n'est pas fiable ici.
  function open(button: HTMLElement, challenge: Challenge | null) {
    opener.current = button
    setNotice(undefined)
    setEditing({ challenge })
  }

  function done(message: string) {
    setEditing(undefined)
    setNotice(message)
  }

  return (
    <section aria-labelledby="titre-page">
      <PageTitle>Administration PULSE</PageTitle>

      <div className="admin-bar">
        <nav aria-label="Sections de l'administration">
          <ul className="tabs">
            <li>
              <NavLink to="/admin" end>
                Défis
              </NavLink>
            </li>
            <li>
              <NavLink to="/admin/contenus">Contenus (secondaire)</NavLink>
            </li>
          </ul>
        </nav>
        <button type="button" className="btn" onClick={(event) => open(event.currentTarget, null)}>
          + Créer un défi
        </button>
      </div>

      {notice && (
        <Alert ref={noticeRef} tone="info">
          <p>{notice}</p>
        </Alert>
      )}

      {editing && (
        <ChallengeForm
          key={editing.challenge?.challengeId ?? 'nouveau'}
          challenge={editing.challenge ?? undefined}
          onDone={done}
          onCancel={() => {
            setEditing(undefined)
            opener.current?.focus()
          }}
        />
      )}

      {challenges.isPending && <p role="status">Chargement des défis…</p>}

      {challenges.isError && (
        <Alert tone="error">
          <p>{challenges.error.message}</p>
        </Alert>
      )}

      {challenges.data?.length === 0 && (
        <div className="card empty">
          <h2>Aucun défi</h2>
          <p>Créez le premier défi proposé aux utilisateurs.</p>
          <button type="button" className="btn" onClick={(event) => open(event.currentTarget, null)}>
            Créer un défi
          </button>
        </div>
      )}

      {challenges.data && challenges.data.length > 0 && (
        <div className="table-scroll" role="region" aria-labelledby="legende-defis" tabIndex={0}>
          <table className="table">
            <caption id="legende-defis" className="visually-hidden">
              Défis proposés aux utilisateurs
            </caption>
            <thead>
              <tr>
                <th scope="col">Titre</th>
                <th scope="col">Catégorie</th>
                <th scope="col">Statut</th>
                <th scope="col">Période</th>
                <th scope="col">Cible</th>
                <th scope="col">Actions</th>
              </tr>
            </thead>
            <tbody>
              {challenges.data.map((challenge) => {
                const action = challenge.status === 'CLOSED' ? 'Consulter' : 'Modifier'
                return (
                  <tr key={challenge.challengeId}>
                    <td>{challenge.title}</td>
                    <td>{CATEGORY_LABELS[challenge.category]}</td>
                    <td>
                      <span className={`status status--${challenge.status.toLowerCase()}`}>
                        {STATUS_LABELS[challenge.status]}
                      </span>
                    </td>
                    <td>
                      {shortDate(challenge.startDate)} → {shortDate(challenge.endDate)}
                    </td>
                    <td>{formatTarget(challenge)}</td>
                    <td>
                      <button
                        type="button"
                        className="btn btn--secondary btn--small"
                        aria-label={`${action} ${challenge.title}`}
                        onClick={(event) => open(event.currentTarget, challenge)}
                      >
                        {action}
                      </button>
                    </td>
                  </tr>
                )
              })}
            </tbody>
          </table>
        </div>
      )}

      {/* Bandeau permanent, sous le tableau comme UX p.10. */}
      <p className="admin-privacy">
        L'administration fonctionnelle ne donne aucun accès aux objectifs, préférences ou progressions
        individuelles.
      </p>
    </section>
  )
}
