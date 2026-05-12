use std::str::FromStr;

use sqlx::{
    SqlitePool,
    sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous},
    types::chrono,
};

/// Open (or create) the SQLite database at `url`, apply all migrations,
/// and return a ready-to-use connection pool.
pub async fn open(url: &str) -> Result<SqlitePool, sqlx::Error> {
    let opts = SqliteConnectOptions::from_str(url)?
        .create_if_missing(true)
        .foreign_keys(true)
        .journal_mode(SqliteJournalMode::Wal)
        .synchronous(SqliteSynchronous::Normal);

    let pool = SqlitePoolOptions::new()
        .max_connections(10)
        .connect_with(opts)
        .await?;

    sqlx::migrate!("./migrations").run(&pool).await?;

    Ok(pool)
}

#[derive(Debug, Clone)]
pub struct LoggedInUser {
    pub did: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub rev: String,
}

pub async fn get_logged_in_user(
    pool: &SqlitePool,
    did: &str,
) -> sqlx::Result<Option<LoggedInUser>> {
    sqlx::query_as!(
        LoggedInUser,
        r#"
        SELECT
            did        AS "did!: String",
            created_at AS "created_at!: chrono::DateTime<chrono::Utc>",
            rev        AS "rev!: String"
        FROM logged_in_users
        WHERE did = ?
        "#,
        did
    )
    .fetch_optional(pool)
    .await
}

pub async fn insert_logged_in_user(
    pool: &SqlitePool,
    did: &str,
    rev: &str,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO logged_in_users (did, rev) VALUES (?, ?)",
        did,
        rev,
    )
    .execute(pool)
    .await?;
    Ok(())
}

// #[cfg(test)]
// mod tests {
//     use super::*;

//     #[tokio::test]
//     async fn insert_and_get_logged_in_user() {
//         let dir = tempfile::tempdir().expect("tempdir");
//         let pool = open(&dir.path().join("test.sqlite"))
//             .await
//             .expect("open pool");

//         let did = "did:plc:abc123";
//         let rev = "rev1";
//         sqlx::query_as!(
//             "INSERT INTO logged_in_users (did, rev) VALUES (?, ?)",
//             did,
//             rev,
//         )
//         .execute(&pool)
//         .await
//         .expect("insert");

//         let found = get_logged_in_user(&pool, did)
//             .await
//             .expect("get")
//             .expect("row");
//         assert_eq!(found.did, did);
//         assert_eq!(found.rev, rev);

//         let missing = get_logged_in_user(&pool, "did:plc:nope")
//             .await
//             .expect("get missing");
//         assert!(missing.is_none());
//     }
// }
