import { Link } from 'react-router'
import { PageTitle } from '../layout/PageTitle'
import { homeFor, useSession } from '../session/session'

/** `/acces-refuse` (UX p.11 « Accès refusé », F1-R41). */
export function AccessDenied() {
  const session = useSession()
  const home = session.data?.status === 'ok' ? homeFor(session.data.user.role) : '/connexion'

  return (
    <section aria-labelledby="titre-page" className="card denied">
      <p className="badge badge--danger">Accès refusé</p>
      <PageTitle>Droits insuffisants</PageTitle>
      <p>
        Cet espace est réservé à un autre profil. Cette restriction est appliquée par le serveur PULSE, pas seulement
        par l'interface.
      </p>
      <Link to={home} className="btn">
        Revenir à mon espace
      </Link>
    </section>
  )
}
