// Formes de réponse de /me/challenges (spec/api/endpoints.md → ChallengeView).
// Écrites à la main en attendant les types générés depuis l'OpenAPI.

export type ChallengeStatus = 'OPEN' | 'UPCOMING' | 'CLOSED'
export type ParticipationStatus = 'ACTIVE' | 'LEFT' | 'COMPLETED'
export type Category = 'ACTIVITE' | 'SOMMEIL' | 'HYDRATATION' | 'STRESS' | 'NUTRITION'

export interface Participation {
  status: ParticipationStatus
  joinedAt: string
  progressValue: number
}

export interface ChallengeView {
  challengeId: string
  title: string
  category: Category
  description: string
  startDate: string
  endDate: string
  targetValue: number
  unit: string
  status: ChallengeStatus
  myParticipation: Participation | null
  canJoin: boolean
}
