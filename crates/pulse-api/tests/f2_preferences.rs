use std::time::Duration;

use pulse_api::{preferences, seed};
use pulse_domain::goal::Category;
use pulse_domain::preferences::{Preferences, PreferredMoment, ReminderFrequency};
use sqlx::PgPool;

const ALEX: &str = "usr-10027";
const SAMIRA: &str = "usr-10028";

fn alex_data() -> Preferences {
    Preferences {
        theme_prioritaire: Category::Activite,
        notifications: true,
        frequence_rappel: ReminderFrequency::Quotidien,
        moment_prefere: PreferredMoment::Matin,
        participation_defis: true,
    }
}

fn changed() -> Preferences {
    Preferences {
        theme_prioritaire: Category::Sommeil,
        notifications: false,
        frequence_rappel: ReminderFrequency::Hebdomadaire,
        moment_prefere: PreferredMoment::Soir,
        participation_defis: false,
    }
}

async fn preference_id(pool: &PgPool, user_id: &str) -> Option<String> {
    sqlx::query_scalar("SELECT preference_id FROM preferences WHERE user_id = $1")
        .bind(user_id)
        .fetch_optional(pool)
        .await
        .unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn acc_pref_02_valeurs_initiales_data(pool: PgPool) {
    seed::reset(&pool).await.unwrap();

    assert_eq!(
        preferences::find(&pool, ALEX).await.unwrap(),
        Some(alex_data())
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn acc_pref_04_persistance(pool: PgPool) {
    seed::reset(&pool).await.unwrap();

    let saved = preferences::upsert(&pool, ALEX, &changed()).await.unwrap();

    assert_eq!(saved, changed());
    assert_eq!(
        preferences::find(&pool, ALEX).await.unwrap(),
        Some(changed())
    );
    assert_eq!(
        preference_id(&pool, ALEX).await.as_deref(),
        Some("pref-001")
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn f2_r01_seules_ses_preferences_changent(pool: PgPool) {
    seed::reset(&pool).await.unwrap();
    let samira_before = preferences::find(&pool, SAMIRA).await.unwrap();

    preferences::upsert(&pool, ALEX, &changed()).await.unwrap();

    assert_eq!(
        preferences::find(&pool, SAMIRA).await.unwrap(),
        samira_before
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn f2_r07_upsert_cree_les_preferences_absentes(pool: PgPool) {
    seed::reset(&pool).await.unwrap();
    sqlx::query("DELETE FROM preferences WHERE user_id = $1")
        .bind(ALEX)
        .execute(&pool)
        .await
        .unwrap();

    assert_eq!(preferences::find(&pool, ALEX).await.unwrap(), None);
    assert_eq!(preference_id(&pool, ALEX).await, None);

    let created = preferences::upsert(&pool, ALEX, &changed()).await.unwrap();

    assert_eq!(created, changed());
    assert_eq!(
        preference_id(&pool, ALEX).await.as_deref(),
        Some("pref-006")
    );
    assert_eq!(
        preferences::find(&pool, ALEX).await.unwrap(),
        Some(changed())
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn f2_r07_deux_premieres_ecritures_simultanees(pool: PgPool) {
    let mut first = pool.begin().await.unwrap();
    sqlx::query(
        "INSERT INTO preferences (preference_id, user_id, theme_prioritaire, notifications, \
           frequence_rappel, moment_prefere, participation_defis) \
         VALUES ('pref-100', $1, 'ACTIVITE', true, 'QUOTIDIEN', 'MATIN', true)",
    )
    .bind(ALEX)
    .execute(&mut *first)
    .await
    .unwrap();

    let body = changed();
    let (second, ()) = tokio::join!(preferences::upsert(&pool, ALEX, &body), async {
        tokio::time::sleep(Duration::from_millis(300)).await;
        first.commit().await.unwrap();
    });

    assert_eq!(second.unwrap(), changed());
    assert_eq!(
        preferences::find(&pool, ALEX).await.unwrap(),
        Some(changed())
    );
    assert_eq!(
        preference_id(&pool, ALEX).await.as_deref(),
        Some("pref-100")
    );
}
