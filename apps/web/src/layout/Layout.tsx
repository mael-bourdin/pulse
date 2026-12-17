import { useQueryClient } from '@tanstack/react-query'
import { useState } from 'react'
import { NavLink, Outlet, useNavigate } from 'react-router'
import { logout, useSession } from '../session/session'
import { Shell } from './Shell'

// Navigation de l'espace personnel (HAC-UX-001 p.5).
const USER_LINKS = [
  { to: '/', label: 'Mon espace', end: true },
  { to: '/objectifs', label: 'Objectifs' },
  { to: '/defis', label: 'Défis' },
  { to: '/progression', label: 'Progression' },
  { to: '/preferences', label: 'Préférences' },
]

/**
 * Pages connectées (F1 → En-tête) : nom affiché et « Se déconnecter » ; en admin, le rôle
 * aussi (UX p.10). Toujours rendu sous une garde de session.
 */
export function Layout({ variant = 'user' }: { variant?: 'user' | 'admin' }) {
  const [menuOpen, setMenuOpen] = useState(false)
  const [leaving, setLeaving] = useState(false)
  const queryClient = useQueryClient()
  const navigate = useNavigate()
  const session = useSession()
  const user = session.data?.status === 'ok' ? session.data.user : undefined
  const links = variant === 'admin' ? [{ to: '/admin', label: 'Administration', end: true }] : USER_LINKS

  async function signOut() {
    setLeaving(true)
    await logout(queryClient).catch(() => undefined)
    void navigate('/connexion', { replace: true })
  }

  const header = (
    <header className="topbar">
      <div className="topbar__inner">
        <span className="brand">PULSE</span>
        <button
          type="button"
          className="menu-toggle"
          aria-expanded={menuOpen}
          aria-controls="menu-principal"
          onClick={() => setMenuOpen((open) => !open)}
        >
          Menu
        </button>
        <nav id="menu-principal" aria-label="Menu principal" className={menuOpen ? 'nav nav--open' : 'nav'}>
          <ul>
            {links.map((link) => (
              <li key={link.to}>
                <NavLink to={link.to} end={link.end} onClick={() => setMenuOpen(false)}>
                  {link.label}
                </NavLink>
              </li>
            ))}
          </ul>
        </nav>
        {user && (
          <div className="user-menu">
            <span className="user-menu__name">
              {variant === 'admin' ? `${user.displayName} • ${user.role}` : user.displayName}
            </span>
            <button type="button" className="btn btn--on-header" onClick={() => void signOut()} disabled={leaving}>
              Se déconnecter
            </button>
          </div>
        )}
      </div>
    </header>
  )

  return (
    <Shell header={header}>
      <Outlet />
    </Shell>
  )
}

/** Pages hors session (connexion, accès refusé) : même structure accessible, sans menu. */
export function BareLayout() {
  return (
    <Shell>
      <Outlet />
    </Shell>
  )
}
