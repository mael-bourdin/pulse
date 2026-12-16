import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { BrowserRouter, Route, Routes } from 'react-router'
import { BareLayout, Layout } from './layout/Layout'
import { AccessDenied } from './pages/AccessDenied'
import { GoalsPage } from './pages/GoalsPage'
import { AdminChallenges } from './pages/AdminChallenges'
import { AdminContents } from './pages/AdminContents'
import { LoginPage } from './pages/LoginPage'
import { Challenges } from './pages/Challenges'
import { Dashboard } from './pages/Dashboard'
import { NotFound } from './pages/NotFound'
import { PreferencesPage } from './pages/PreferencesPage'
import { RequireSession, SessionEvents } from './session/SessionGuard'
import { Progress } from './pages/Progress'

// Aucune mise en cache longue : la session et les données viennent toujours de l'API (ADR-10).
const queryClient = new QueryClient({
  defaultOptions: { queries: { retry: false, refetchOnWindowFocus: false } },
})

// Routes de spec/features/. Gardes de session et de rôle : F1-R41 (l'API reste le vrai contrôle).
export function App() {
  return (
    <QueryClientProvider client={queryClient}>
      <BrowserRouter>
        <SessionEvents />
        <Routes>
          <Route element={<BareLayout />}>
            <Route path="/connexion" element={<LoginPage />} />
            <Route path="/acces-refuse" element={<AccessDenied />} />
          </Route>
          <Route element={<RequireSession role="FUNCTIONAL_ADMIN" />}>
            <Route element={<Layout variant="admin" />}>
              <Route path="/admin" element={<AdminChallenges />} />
              <Route path="/admin/contenus" element={<AdminContents />} />
              <Route path="/admin/*" element={<NotFound />} />
            </Route>
          </Route>
          <Route element={<RequireSession role="USER" />}>
            <Route element={<Layout />}>
              <Route index element={<Dashboard />} />
              <Route path="objectifs" element={<GoalsPage />} />
              <Route path="defis/:challengeId?" element={<Challenges />} />
              <Route path="progression" element={<Progress />} />
              <Route path="preferences" element={<PreferencesPage />} />
              <Route path="*" element={<NotFound />} />
            </Route>
          </Route>
        </Routes>
      </BrowserRouter>
    </QueryClientProvider>
  )
}
