import { useSession } from '../../session/session'
import type { Preferences } from './api'
import { THEME_LABELS, reminderSummary } from './labels'

export function ProfileSummary({ preferences }: { preferences: Preferences | null }) {
  const session = useSession()
  const user = session.data?.status === 'ok' ? session.data.user : undefined

  return (
    <section className="card profile" aria-labelledby="titre-profil">
      <h2 id="titre-profil">Profil de référence</h2>
      {user && (
        <>
          <p className="profile__name">{user.displayName}</p>
          <p>{user.email}</p>
        </>
      )}
      {preferences && (
        <ul className="profile__list">
          <li>Thème prioritaire : {THEME_LABELS[preferences.themePrioritaire]}</li>
          <li>Notifications : {preferences.notifications ? 'activées' : 'désactivées'}</li>
          <li>Rappel : {reminderSummary(preferences)}</li>
          <li>Participation aux défis : {preferences.participationDefis ? 'oui' : 'non'}</li>
        </ul>
      )}
    </section>
  )
}
