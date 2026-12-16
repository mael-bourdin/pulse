import type { ReactNode } from 'react'
import { NavLink } from 'react-router'

/** Onglets « Défis » et « Contenus (secondaire) », avec le bouton de création de l'onglet (UX p.10). */
export function AdminTabs({ children }: { children: ReactNode }) {
  return (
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
      {children}
    </div>
  )
}

/** Bandeau permanent, sous le tableau comme UX p.10 (F6-R07). */
export function AdminPrivacy() {
  return (
    <p className="admin-privacy">
      L'administration fonctionnelle ne donne aucun accès aux objectifs, préférences ou progressions
      individuelles.
    </p>
  )
}
