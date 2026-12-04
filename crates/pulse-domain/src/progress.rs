//! Synthèse de progression : période, indicateurs et compteurs (spec/features/F5-progression.md).

use crate::challenge::ParticipationStatus;
use crate::goal::GoalStatus;

/// Les 4 indicateurs, dans l'ordre d'affichage : type, libellé et unité (F5-R03).
const INDICATORS: [(&str, &str, &str); 4] = [
    (
        "WEEKLY_ACTIVE_DAYS",
        "Jours avec activité enregistrée",
        "jours",
    ),
    ("STREAK_DAYS", "Série de suivi en cours", "jours"),
    (
        "WELLBEING_CHECKINS",
        "Check-ins bien-être complétés",
        "check-ins",
    ),
    (
        "HYDRATION_DAYS",
        "Jours ayant atteint l'objectif hydratation",
        "jours",
    ),
];

/// Un indicateur de la synthèse.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Indicator<V> {
    pub metric_type: &'static str,
    pub label: &'static str,
    pub unit: &'static str,
    /// `None` sans donnée sur la période : ce n'est jamais une erreur (F5-R07).
    pub value: Option<V>,
}

/// Construit les 4 indicateurs à partir des mesures `(type, valeur)` d'un seul utilisateur sur
/// la période retenue.
///
/// Les autres types, dont `CHALLENGES_ACTIVE` et `GOALS_CLOSED`, sont ignorés (F5-R04).
pub fn indicators<V: Copy>(measures: &[(&str, V)]) -> [Indicator<V>; 4] {
    INDICATORS.map(|(metric_type, label, unit)| Indicator {
        metric_type,
        label,
        unit,
        value: measures
            .iter()
            .find(|(measured, _)| *measured == metric_type)
            .map(|&(_, value)| value),
    })
}

/// Période de la synthèse : celle de la métrique la plus récente (F5-R02).
///
/// `periods` contient les couples `(début, fin)` des métriques d'un seul utilisateur. La plus
/// récente est celle qui finit le plus tard, puis qui commence le plus tard. `None` sans métrique.
pub fn latest_period<D: Copy + Ord>(periods: &[(D, D)]) -> Option<(D, D)> {
    periods
        .iter()
        .copied()
        .max_by_key(|&(start, end)| (end, start))
}

/// Nombre de défis actifs, compté sur les participations d'un seul utilisateur (F5-R04).
pub fn active_participations(participations: &[ParticipationStatus]) -> usize {
    participations
        .iter()
        .filter(|&&status| status == ParticipationStatus::Active)
        .count()
}

/// Nombre d'objectifs d'un utilisateur dans chaque état (F5-R04).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GoalCounts {
    pub active: usize,
    pub suspended: usize,
    pub closed: usize,
}

/// Compte les objectifs d'un seul utilisateur par état, jamais depuis les métriques (F5-R04).
pub fn goal_counts(goals: &[GoalStatus]) -> GoalCounts {
    goals
        .iter()
        .fold(GoalCounts::default(), |mut counts, status| {
            match status {
                GoalStatus::Active => counts.active += 1,
                GoalStatus::Suspended => counts.suspended += 1,
                GoalStatus::Closed => counts.closed += 1,
            }
            counts
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn f5_r03_quatre_indicateurs_dans_l_ordre() {
        let types = indicators::<u32>(&[]).map(|i| (i.metric_type, i.unit));
        assert_eq!(
            types,
            [
                ("WEEKLY_ACTIVE_DAYS", "jours"),
                ("STREAK_DAYS", "jours"),
                ("WELLBEING_CHECKINS", "check-ins"),
                ("HYDRATION_DAYS", "jours"),
            ]
        );
    }

    #[test]
    fn acc_prog_02_valeurs_data_alex() {
        let values = indicators(&[("STREAK_DAYS", 4), ("WEEKLY_ACTIVE_DAYS", 5)]).map(|i| i.value);
        assert_eq!(values, [Some(5), Some(4), None, None]);
    }

    #[test]
    fn acc_prog_05_sans_donnee_valeur_absente() {
        let empty = indicators::<u32>(&[]);
        assert!(empty.iter().all(|i| i.value.is_none()));
        assert_eq!(empty[0].label, "Jours avec activité enregistrée");
    }

    #[test]
    fn f5_r04_compteurs_de_data_ignores() {
        let values = indicators(&[("CHALLENGES_ACTIVE", 2), ("GOALS_CLOSED", 1)]).map(|i| i.value);
        assert_eq!(values, [None; 4]);
    }

    #[test]
    fn f5_r02_periode_la_plus_recente() {
        let periods = [
            ("2026-02-02", "2026-02-08"),
            ("2026-02-09", "2026-02-15"),
            ("2026-01-26", "2026-02-01"),
        ];
        assert_eq!(latest_period(&periods), Some(("2026-02-09", "2026-02-15")));
    }

    #[test]
    fn f5_r02_a_fin_egale_le_debut_le_plus_tardif() {
        let periods = [("2026-02-09", "2026-02-15"), ("2026-02-01", "2026-02-15")];
        assert_eq!(latest_period(&periods), Some(("2026-02-09", "2026-02-15")));
    }

    #[test]
    fn f5_r02_sans_metrique_pas_de_periode() {
        assert_eq!(latest_period::<u32>(&[]), None);
    }

    #[test]
    fn f5_r04_seules_les_participations_actives_comptent() {
        use crate::challenge::ParticipationStatus::{Active, Completed, Left};
        // Alex dans DATA : part-001 ACTIVE, part-006 LEFT, part-007 COMPLETED.
        assert_eq!(active_participations(&[Active, Left, Completed]), 1);
        assert_eq!(active_participations(&[]), 0);
    }

    #[test]
    fn f5_r04_objectifs_comptes_par_etat() {
        use crate::goal::GoalStatus::{Active, Closed, Suspended};
        // Alex dans DATA : goal-001 et goal-002 ACTIVE, goal-009 CLOSED.
        assert_eq!(
            goal_counts(&[Active, Active, Closed]),
            GoalCounts {
                active: 2,
                suspended: 0,
                closed: 1
            }
        );
        // Samira : goal-003 et goal-010 ACTIVE, goal-004 SUSPENDED.
        assert_eq!(
            goal_counts(&[Active, Suspended, Active]),
            GoalCounts {
                active: 2,
                suspended: 1,
                closed: 0
            }
        );
        assert_eq!(goal_counts(&[]), GoalCounts::default());
    }
}
