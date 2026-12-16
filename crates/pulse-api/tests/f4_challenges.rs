//! Défis en base (F4-R01 à R11). Les contrôles de session et de rôle, et les appels HTTP,
//! arrivent avec les routes `/api/v1/me/challenges`, une fois la session F1 en place.

use chrono::NaiveDate;
use pulse_api::challenges::{self, ChallengeView};
use pulse_api::error::AppError;
use pulse_api::seed;
use serde_json::json;
use sqlx::PgPool;

const ALEX: &str = "usr-10027";
const MEHDI: &str = "usr-10031";

fn today() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 2, 15).unwrap()
}

async fn seeded(pool: &PgPool) {
    seed::reset(pool).await.unwrap();
}

/// `(statut de ma participation, canJoin)`.
fn mine(view: &ChallengeView) -> (Option<&str>, bool) {
    let status = view.my_participation.as_ref().map(|p| p.status.as_str());
    (status, view.can_join)
}

#[sqlx::test(migrations = "../../migrations")]
async fn acc_chal_01_liste_6_defis(pool: PgPool) {
    seeded(&pool).await;
    let list = challenges::list(&pool, ALEX).await.unwrap();
    assert_eq!(list.len(), 6);

    // Exactement les champs de `ChallengeView`, les nombres en nombres JSON.
    let first = serde_json::to_value(&list[0]).unwrap();
    assert_eq!(first["challengeId"], "chl-001");
    assert_eq!(first["targetValue"], json!(10000.0));
    assert_eq!(first["myParticipation"]["progressValue"], json!(7800.0));
    assert_eq!(first["myParticipation"]["joinedAt"], "2026-02-01");
    assert!(first.get("createdBy").is_none());
    assert_eq!(first["myParticipation"].as_object().unwrap().len(), 3);
}

#[sqlx::test(migrations = "../../migrations")]
async fn f4_r02_ma_participation(pool: PgPool) {
    seeded(&pool).await;
    let list = challenges::list(&pool, ALEX).await.unwrap();
    let got: Vec<_> = list.iter().take(5).map(mine).collect();
    assert_eq!(
        got,
        [
            (Some("ACTIVE"), false),
            (Some("LEFT"), true),
            (None, false),
            (Some("COMPLETED"), false),
            (None, true),
        ]
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn acc_chal_03_rejoindre_open(pool: PgPool) {
    seeded(&pool).await;
    let view = challenges::join(&pool, ALEX, "chl-005", today())
        .await
        .unwrap();
    let participation = view.my_participation.clone().unwrap();
    assert_eq!(mine(&view), (Some("ACTIVE"), false));
    assert_eq!(participation.joined_at, today());
    assert!(participation.progress_value.is_zero());
}

#[sqlx::test(migrations = "../../migrations")]
async fn f4_r07_rejoindre_apres_left(pool: PgPool) {
    seeded(&pool).await;
    challenges::join(&pool, ALEX, "chl-002", today())
        .await
        .unwrap();
    let rows: Vec<(String, String)> = sqlx::query_as(
        "SELECT participation_id, status::text FROM participations \
         WHERE challenge_id = 'chl-002' AND user_id = $1 ORDER BY participation_id",
    )
    .bind(ALEX)
    .fetch_all(&pool)
    .await
    .unwrap();
    let rows: Vec<_> = rows
        .iter()
        .map(|(id, s)| (id.as_str(), s.as_str()))
        .collect();
    assert_eq!(rows, [("part-006", "LEFT"), ("part-011", "ACTIVE")]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn f4_r04_identifiant_au_dela_de_999(pool: PgPool) {
    seeded(&pool).await;
    // La séquence passe 999 : l'identifiant garde tous ses chiffres au lieu d'être tronqué.
    sqlx::query("SELECT setval('participation_seq', 999)")
        .execute(&pool)
        .await
        .unwrap();
    challenges::join(&pool, ALEX, "chl-005", today())
        .await
        .unwrap();
    let id: String = sqlx::query_scalar(
        "SELECT participation_id FROM participations WHERE user_id = $1 AND challenge_id = 'chl-005'",
    )
    .bind(ALEX)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(id, "part-1000");
}

#[sqlx::test(migrations = "../../migrations")]
async fn acc_chal_04_participation_creee_pour_l_utilisateur_de_la_session(pool: PgPool) {
    seeded(&pool).await;
    let others = |pool: PgPool| async move {
        sqlx::query_scalar::<_, i64>(
            "SELECT count(*) FROM participations WHERE challenge_id = 'chl-005' AND user_id <> $1",
        )
        .bind(MEHDI)
        .fetch_one(&pool)
        .await
        .unwrap()
    };
    let before = others(pool.clone()).await;
    challenges::join(&pool, MEHDI, "chl-005", today())
        .await
        .unwrap();
    let row: (String, NaiveDate, String, String) = sqlx::query_as(
        "SELECT user_id, joined_at, progress_value::text, status::text \
         FROM participations WHERE challenge_id = 'chl-005' AND user_id = $1",
    )
    .bind(MEHDI)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(row, (MEHDI.into(), today(), "0.00".into(), "ACTIVE".into()));
    // Aucune ligne n'est créée ni modifiée pour quelqu'un d'autre.
    assert_eq!(others(pool).await, before);
}

#[sqlx::test(migrations = "../../migrations")]
async fn acc_chal_05_pas_de_doublon_actif(pool: PgPool) {
    seeded(&pool).await;
    // Alex est déjà ACTIVE sur chl-001 (part-001) : refus par la règle du domaine, sans écriture.
    let error = challenges::join(&pool, ALEX, "chl-001", today())
        .await
        .unwrap_err();
    assert!(matches!(error, AppError::AlreadyJoined), "{error:?}");
    let count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM participations WHERE challenge_id = 'chl-001' AND user_id = $1",
    )
    .bind(ALEX)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(count, 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn acc_chal_05_deux_inscriptions_simultanees(pool: PgPool) {
    seeded(&pool).await;
    let (a, b) = tokio::join!(
        challenges::join(&pool, ALEX, "chl-005", today()),
        challenges::join(&pool, ALEX, "chl-005", today()),
    );
    let refused = [a, b]
        .into_iter()
        .filter_map(Result::err)
        .collect::<Vec<_>>();
    assert!(
        matches!(refused.as_slice(), [AppError::AlreadyJoined]),
        "{refused:?}"
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn acc_chal_06_closed_refuse(pool: PgPool) {
    seeded(&pool).await;
    for (id, message) in [
        (
            "chl-004",
            "Ce défi est terminé : il n'est plus possible de le rejoindre.",
        ),
        ("chl-003", "Ce défi n'a pas encore commencé."),
    ] {
        let error = challenges::join(&pool, ALEX, id, today())
            .await
            .unwrap_err();
        assert_eq!(error.code(), "CHALLENGE_NOT_JOINABLE");
        assert_eq!(error.message(), message);
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn acc_chal_07_quitter(pool: PgPool) {
    seeded(&pool).await;
    let view = challenges::leave(&pool, ALEX, "chl-001").await.unwrap();
    assert_eq!(mine(&view), (Some("LEFT"), true));
    let again = challenges::leave(&pool, ALEX, "chl-001").await.unwrap_err();
    assert!(matches!(again, AppError::NotJoined));
}

#[sqlx::test(migrations = "../../migrations")]
async fn acc_chal_08_ma_progression_seule(pool: PgPool) {
    seeded(&pool).await;
    // Mehdi n'est pas dans chl-001, où trois autres personnes participent.
    let view = challenges::get(&pool, MEHDI, "chl-001").await.unwrap();
    assert_eq!(mine(&view), (None, true));
}

#[sqlx::test(migrations = "../../migrations")]
async fn f4_r10_defi_inconnu(pool: PgPool) {
    seeded(&pool).await;
    let errors = [
        challenges::get(&pool, ALEX, "chl-999").await.unwrap_err(),
        challenges::join(&pool, ALEX, "chl-999", today())
            .await
            .unwrap_err(),
        challenges::leave(&pool, ALEX, "chl-999").await.unwrap_err(),
    ];
    assert!(errors.iter().all(|e| matches!(e, AppError::NotFound)));
}

#[sqlx::test(migrations = "../../migrations")]
async fn f4_r11_statut_jamais_calcule(pool: PgPool) {
    seeded(&pool).await;
    let after_end = NaiveDate::from_ymd_opt(2026, 6, 1).unwrap();
    let view = challenges::join(&pool, MEHDI, "chl-001", after_end)
        .await
        .unwrap();
    assert_eq!(view.challenge.status, "OPEN");
    let upcoming = challenges::get(&pool, MEHDI, "chl-003").await.unwrap();
    assert_eq!(upcoming.challenge.status, "UPCOMING");
}
