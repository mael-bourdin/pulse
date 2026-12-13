import type { PreferredMoment, Preferences, ReminderFrequency, Theme } from './api'

export const THEME_LABELS: Record<Theme, string> = {
  ACTIVITE: 'Activité',
  SOMMEIL: 'Sommeil',
  HYDRATATION: 'Hydratation',
  STRESS: 'Gestion du stress',
  NUTRITION: 'Nutrition',
}

export const FREQUENCY_LABELS: Record<ReminderFrequency, string> = {
  QUOTIDIEN: 'Quotidien',
  HEBDOMADAIRE: 'Hebdomadaire',
  AUCUN: 'Aucun rappel',
}

export const MOMENT_LABELS: Record<PreferredMoment, string> = {
  MATIN: 'Matin',
  MIDI: 'Midi',
  SOIR: 'Soir',
}

const MOMENT_IN_SENTENCE: Record<PreferredMoment, string> = {
  MATIN: 'le matin',
  MIDI: 'le midi',
  SOIR: 'le soir',
}

export function reminderSummary({ frequenceRappel, momentPrefere }: Preferences): string {
  const frequency = FREQUENCY_LABELS[frequenceRappel]
  return frequenceRappel === 'AUCUN' ? frequency : `${frequency}, ${MOMENT_IN_SENTENCE[momentPrefere]}`
}
