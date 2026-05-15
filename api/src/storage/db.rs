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

pub async fn insert_feed_entry(
    pool: &SqlitePool,
    at_uri: &str,
    did: &str,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT OR IGNORE INTO feed (at_uri, did) VALUES (?, ?)",
        at_uri,
        did,
    )
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn insert_relationship(
    pool: &SqlitePool,
    user: &str,
    follows: &str,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT OR IGNORE INTO relationships (user, follows) VALUES (?, ?)",
        user,
        follows,
    )
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn is_followed_by_any(pool: &SqlitePool, did: &str) -> sqlx::Result<bool> {
    let row = sqlx::query!(
        r#"SELECT EXISTS(SELECT 1 FROM relationships WHERE follows = ?) AS "exists!: i64""#,
        did
    )
    .fetch_one(pool)
    .await?;
    Ok(row.exists != 0)
}

pub struct FeedRow {
    pub rowid: i64,
    pub at_uri: String,
    pub did: String,
}

pub async fn list_feed_for_user(
    pool: &SqlitePool,
    user: &str,
    cursor: Option<i64>,
    limit: i64,
) -> sqlx::Result<Vec<FeedRow>> {
    let cursor = cursor.unwrap_or(i64::MAX);
    sqlx::query_as!(
        FeedRow,
        r#"
        SELECT
            f.rowid  AS "rowid!: i64",
            f.at_uri AS "at_uri!: String",
            f.did    AS "did!: String"
        FROM feed f
        JOIN relationships r ON r.follows = f.did
        WHERE r.user = ? AND f.rowid < ?
        ORDER BY f.rowid DESC
        LIMIT ?
        "#,
        user,
        cursor,
        limit,
    )
    .fetch_all(pool)
    .await
}

pub async fn get_firehose_cursor(pool: &SqlitePool, host: &str) -> sqlx::Result<Option<i64>> {
    let row = sqlx::query!(
        r#"SELECT seq AS "seq!: i64" FROM firehose_cursors WHERE host = ?"#,
        host
    )
    .fetch_optional(pool)
    .await?;
    Ok(row.map(|r| r.seq))
}

pub async fn upsert_firehose_cursor(
    pool: &SqlitePool,
    host: &str,
    seq: i64,
) -> sqlx::Result<()> {
    sqlx::query!(
        r#"
        INSERT INTO firehose_cursors (host, seq)
        VALUES (?, ?)
        ON CONFLICT(host) DO UPDATE
            SET seq = excluded.seq,
                updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
        "#,
        host,
        seq,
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
