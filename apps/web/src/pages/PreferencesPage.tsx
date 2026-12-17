import { ApiError } from '../api/client'
import { Alert } from '../components/Alert'
import { PreferencesForm } from '../features/preferences/PreferencesForm'
import { ProfileSummary } from '../features/preferences/ProfileSummary'
import { usePreferences } from '../features/preferences/api'
import { PageTitle } from '../layout/PageTitle'

export function PreferencesPage() {
  const query = usePreferences()
  const absent = query.error instanceof ApiError && query.error.code === 'NOT_FOUND'
  const preferences = query.data ?? (absent ? null : undefined)

  return (
    <section aria-labelledby="titre-page">
      <PageTitle>Mes préférences</PageTitle>
      <p className="muted">Ces paramètres personnalisent votre expérience PULSE.</p>

      {query.isPending && <p role="status">Chargement de vos préférences…</p>}
      {query.isError && preferences === undefined && (
        <Alert tone="error">
          <p>Impossible de charger vos préférences. Réessayez.</p>
          <button type="button" className="btn btn--secondary" onClick={() => void query.refetch()}>
            Réessayer
          </button>
        </Alert>
      )}
      {preferences !== undefined && (
        <div className="preferences">
          <ProfileSummary preferences={preferences} />
          <PreferencesForm saved={preferences} />
        </div>
      )}
    </section>
  )
}
