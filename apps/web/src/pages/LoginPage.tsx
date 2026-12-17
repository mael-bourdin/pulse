import { useMutation, useQueryClient } from '@tanstack/react-query'
import { type FormEvent, useEffect, useRef, useState } from 'react'
import { Navigate, useLocation, useNavigate } from 'react-router'
import { ApiError } from '../api/client'
import { Alert } from '../components/Alert'
import { PageTitle } from '../layout/PageTitle'
import { type LoginReason, useRedirectIfLoggedIn } from '../session/SessionGuard'
import { LOGIN_KEY, homeFor, login, setSession } from '../session/session'

interface LoginError {
  tone: 'error' | 'warning' | 'info'
  title: string
  text: string
}

/** Messages de la page de connexion, selon le `code` de l'erreur (F1 → Écrans, F1-R43). */
function loginError(error: unknown): LoginError {
  const code = error instanceof ApiError ? error.code : 'NETWORK_ERROR'
  switch (code) {
    case 'LOGIN_INVALID_REQUEST':
      return {
        tone: 'error',
        title: 'Connexion impossible',
        text: 'Veuillez renseigner votre adresse e-mail et votre mot de passe.',
      }
    case 'LOGIN_INVALID_CREDENTIALS':
      return { tone: 'error', title: 'Connexion impossible', text: 'Adresse e-mail ou mot de passe incorrect.' }
    case 'ACCOUNT_DISABLED':
      return {
        tone: 'error',
        title: 'Accès non autorisé',
        text: "Ce compte n'est pas autorisé à accéder à PULSE. Contactez votre référent HealthAI Coach.",
      }
    case 'TOO_MANY_ATTEMPTS':
      return { tone: 'error', title: 'Trop de tentatives', text: 'Trop de tentatives. Réessayez dans une minute.' }
    default:
      // 503, réseau ou erreur inattendue : jamais présenté comme un refus d'identifiants.
      return {
        tone: 'warning',
        title: 'Service momentanément indisponible',
        text: 'Le service de connexion est momentanément indisponible. Réessayez dans quelques instants.',
      }
  }
}

const REASONS: Record<LoginReason, LoginError> = {
  // Bandeau d'information, pas une erreur.
  expired: { tone: 'info', title: '', text: 'Votre session a expiré. Merci de vous reconnecter.' },
  disabled: { tone: 'error', title: 'Accès non autorisé', text: "Votre compte n'est plus autorisé à accéder à PULSE." },
}

/** `/connexion` (UX p.4, F1-R40, F1-R42, F1-R43). */
export function LoginPage() {
  const queryClient = useQueryClient()
  const navigate = useNavigate()
  const location = useLocation()
  const alreadyHome = useRedirectIfLoggedIn()
  // Raison lue une seule fois, puis retirée de l'historique : le bandeau ne revient pas
  // après un rechargement de la page.
  const [reason] = useState(() => (location.state as { reason?: LoginReason } | null)?.reason)
  useEffect(() => {
    if (location.state) void navigate('.', { replace: true, state: null })
  }, [location.state, navigate])

  const [email, setEmail] = useState('')
  const [password, setPassword] = useState('')
  const [fieldErrors, setFieldErrors] = useState<{ email?: string; password?: string }>({})
  const alertRef = useRef<HTMLDivElement>(null)

  const mutation = useMutation({
    mutationKey: LOGIN_KEY,
    mutationFn: () => login(email.trim(), password),
    onSuccess: (user) => {
      setSession(queryClient, { status: 'ok', user })
      void navigate(homeFor(user.role), { replace: true })
    },
    onError: () => setPassword(''),
  })

  // Le focus passe sur l'alerte en cas d'erreur (accessibilité, UX p.4).
  useEffect(() => {
    if (mutation.isError) alertRef.current?.focus()
  }, [mutation.isError, mutation.submittedAt])

  // Bandeau d'arrivée (session expirée, compte désactivé) : présent dès l'affichage, il ne
  // serait pas annoncé par `role="status"` ; le focus le fait lire (T-107).
  useEffect(() => {
    if (reason) alertRef.current?.focus()
  }, [reason])

  if (alreadyHome && !mutation.isPending) return <Navigate to={alreadyHome} replace />

  function submit(event: FormEvent) {
    event.preventDefault()
    const errors = {
      email: email.trim() ? undefined : "L'adresse e-mail est obligatoire.",
      password: password ? undefined : 'Le mot de passe est obligatoire.',
    }
    setFieldErrors(errors)
    // Le focus sur le premier champ en erreur fait lire son libellé et son message (T-107).
    if (errors.email) return document.getElementById('email')?.focus()
    if (errors.password) return document.getElementById('password')?.focus()
    mutation.mutate()
  }

  const error = mutation.isError ? loginError(mutation.error) : reason ? REASONS[reason] : undefined

  return (
    <div className="login">
      <section className="login__intro" aria-labelledby="bienvenue">
        {/* Pas un titre : le seul h1 de la page, « Se connecter », vient après dans le DOM. */}
        <p id="bienvenue" className="login__welcome">
          Bienvenue dans PULSE
        </p>
        <p>Votre espace personnel pour suivre vos objectifs, vos défis et votre progression.</p>
        <div className="privacy">
          <p className="privacy__title">Confidentialité</p>
          <p>Votre employeur n'accède pas à vos données individuelles.</p>
        </div>
      </section>

      <section className="login__form card" aria-labelledby="titre-page">
        <PageTitle>Se connecter</PageTitle>
        <p className="muted">Tous les champs sont obligatoires.</p>
        <form noValidate onSubmit={submit}>
          <div className="field">
            <label htmlFor="email">Adresse e-mail</label>
            <input
              id="email"
              type="email"
              autoComplete="username"
              required
              value={email}
              onChange={(event) => setEmail(event.target.value)}
              aria-invalid={fieldErrors.email ? true : undefined}
              aria-describedby={fieldErrors.email ? 'email-erreur' : undefined}
            />
            {fieldErrors.email && (
              <p id="email-erreur" className="field__error">
                {fieldErrors.email}
              </p>
            )}
          </div>
          <div className="field">
            <label htmlFor="password">Mot de passe</label>
            <input
              id="password"
              type="password"
              autoComplete="current-password"
              required
              value={password}
              onChange={(event) => setPassword(event.target.value)}
              aria-invalid={fieldErrors.password ? true : undefined}
              aria-describedby={fieldErrors.password ? 'password-erreur' : undefined}
            />
            {fieldErrors.password && (
              <p id="password-erreur" className="field__error">
                {fieldErrors.password}
              </p>
            )}
          </div>
          <button type="submit" className="btn" disabled={mutation.isPending}>
            {mutation.isPending ? 'Connexion…' : 'Se connecter'}
          </button>
        </form>
        {error && (
          <Alert ref={alertRef} tone={error.tone} title={error.title || undefined}>
            <p>{error.text}</p>
          </Alert>
        )}
      </section>
    </div>
  )
}
