import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { BrowserRouter, Route, Routes } from 'react-router'
import { BareLayout, Layout } from './layout/Layout'
import { AccessDenied } from './pages/AccessDenied'
import { AdminChallenges } from './pages/AdminChallenges'
import { AdminContents } from './pages/AdminContents'
import { LoginPage } from './pages/LoginPage'
import { NotFound } from './pages/NotFound'
import { Placeholder } from './pages/Placeholder'
import { RequireSession, SessionEvents } from './session/SessionGuard'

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
              <Route index element={<Placeholder title="Mon espace" ticket="F5" />} />
              <Route path="objectifs" element={<Placeholder title="Mes objectifs" ticket="F3" />} />
              <Route path="defis" element={<Placeholder title="Défis" ticket="F4" />} />
              <Route path="defis/:challengeId" element={<Placeholder title="Défi" ticket="F4" />} />
              <Route path="progression" element={<Placeholder title="Ma progression" ticket="F5" />} />
              <Route path="preferences" element={<Placeholder title="Mes préférences" ticket="F2" />} />
              <Route path="*" element={<NotFound />} />
            </Route>
          </Route>
        </Routes>
      </BrowserRouter>
    </QueryClientProvider>
  )
}
