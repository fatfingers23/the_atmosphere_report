//! Firehose WebSocket subscriber.
//!
//! Connects to an ATProto relay's `com.atproto.sync.subscribeRepos` endpoint,
//! reconnects with exponential backoff on failure, and persists the latest
//! sequence number as a cursor in the `firehose_cursors` table.
//!
//! Commit ops whose collection NSID is in [`TRACKED_NSIDS`] and whose action
//! is `Create` are indexed into the `feed` table.

use std::time::Duration;

use futures::StreamExt;
use jacquard_api::com_atproto::sync::subscribe_repos::{
    Commit, RepoOpAction, SubscribeRepos, SubscribeReposMessage,
};
use jacquard_common::deps::fluent_uri::Uri;
use jacquard_common::xrpc::SubscriptionExt;
use jacquard_common::{StreamErrorKind, TungsteniteClient};
use log::{info, trace, warn};
use sqlx::SqlitePool;
use tokio_util::sync::CancellationToken;

use crate::storage::db;

const MAX_BACKOFF_SECS: u64 = 64;
const CURSOR_SAVE_EVERY: u64 = 1000;

const TRACKED_NSIDS: &[&str] = &[
    "sh.tangled.feed.star",
    "fm.teal.alpha.feed.play",
    "dev.npmx.feed.like",
];

pub struct Subscriber {
    host: String,
    db: SqlitePool,
}

impl Subscriber {
    pub fn new(host: String, db: SqlitePool) -> Self {
        Self { host, db }
    }

    pub async fn run(&mut self, token: CancellationToken) -> anyhow::Result<()> {
        let base = Uri::parse(format!("wss://{}", self.host))
            .map_err(|e| anyhow::anyhow!("invalid firehose host: {e:?}"))?
            .to_owned();

        let client = TungsteniteClient::new();
        let mut backoff_secs: u64 = 1;
        let mut cursor: Option<i64> = db::get_firehose_cursor(&self.db, &self.host)
            .await
            .ok()
            .flatten();

        loop {
            if token.is_cancelled() {
                return Ok(());
            }

            let params = SubscribeRepos { cursor };

            let stream = tokio::select! {
                _ = token.cancelled() => return Ok(()),
                r = client.subscription(base.clone()).subscribe(&params) => r,
            };

            let stream = match stream {
                Ok(s) => s,
                Err(e) => {
                    warn!(
                        "firehose: connect failed host={} err={e} backoff_secs={backoff_secs}",
                        self.host
                    );
                    if !sleep_cancellable(&token, Duration::from_secs(backoff_secs)).await {
                        return Ok(());
                    }
                    backoff_secs = (backoff_secs * 2).min(MAX_BACKOFF_SECS);
                    continue;
                }
            };

            info!("firehose: connected host={}", self.host);
            backoff_secs = 1;

            let (_sink, mut messages) = stream.into_stream();
            let mut processed: u64 = 0;
            let mut last_seq: Option<i64> = cursor;

            loop {
                tokio::select! {
                    _ = token.cancelled() => {
                        persist_cursor(&self.db, &self.host, last_seq).await;
                        return Ok(());
                    }
                    next = messages.next() => {
                        match next {
                            None => {
                                info!("firehose: stream ended host={}; reconnecting", self.host);
                                persist_cursor(&self.db, &self.host, last_seq).await;
                                cursor = last_seq;
                                break;
                            }
                            Some(Err(e)) => {
                                match e.kind() {
                                    StreamErrorKind::Decode
                                    | StreamErrorKind::WrongMessageFormat => {
                                        warn!("firehose: decode error host={} err={e}", self.host);
                                    }
                                    StreamErrorKind::Closed => {
                                        info!("firehose: closed host={}; reconnecting", self.host);
                                        persist_cursor(&self.db, &self.host, last_seq).await;
                                        cursor = last_seq;
                                        break;
                                    }
                                    _ => {
                                        warn!(
                                            "firehose: stream error host={} err={e} backoff={backoff_secs}s",
                                            self.host
                                        );
                                        persist_cursor(&self.db, &self.host, last_seq).await;
                                        cursor = last_seq;
                                        if !sleep_cancellable(&token, Duration::from_secs(backoff_secs)).await {
                                            return Ok(());
                                        }
                                        backoff_secs = (backoff_secs * 2).min(MAX_BACKOFF_SECS);
                                        break;
                                    }
                                }
                            }
                            Some(Ok(msg)) => {
                                processed += 1;
                                if let Some(seq) = seq_of(&msg) {
                                    trace!("firehose: msg seq={seq}");
                                    last_seq = Some(seq);
                                }
                                if let SubscribeReposMessage::Commit(commit) = &msg {
                                    handle_commit(&self.db, commit).await;
                                }
                                if processed % CURSOR_SAVE_EVERY == 0 {
                                    persist_cursor(&self.db, &self.host, last_seq).await;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

async fn handle_commit(pool: &SqlitePool, commit: &Commit<'_>) {
    let did = commit.repo.as_str();

    let candidates: Vec<String> = commit
        .ops
        .iter()
        .filter(|op| matches!(op.action, RepoOpAction::Create))
        .filter_map(|op| {
            let (collection, rkey) = op.path.split_once('/')?;
            if collection.is_empty() || rkey.is_empty() {
                return None;
            }
            if !TRACKED_NSIDS.iter().any(|n| *n == collection) {
                return None;
            }
            Some(format!("at://{did}/{}", op.path))
        })
        .collect();

    if candidates.is_empty() {
        return;
    }

    let any = match db::is_followed_by_any(pool, did).await {
        Ok(v) => v,
        Err(e) => {
            warn!("firehose: is_followed_by_any failed did={did} err={e}");
            return;
        }
    };
    if !any {
        return;
    }

    for at_uri in candidates {
        if let Err(e) = db::insert_feed_entry(pool, &at_uri, did).await {
            warn!("firehose: insert_feed_entry failed at_uri={at_uri} err={e}");
        }
    }
}

async fn persist_cursor(pool: &SqlitePool, host: &str, seq: Option<i64>) {
    let Some(seq) = seq else { return };
    if let Err(e) = db::upsert_firehose_cursor(pool, host, seq).await {
        warn!("firehose: upsert_firehose_cursor failed host={host} seq={seq} err={e}");
    }
}

fn seq_of(msg: &SubscribeReposMessage<'_>) -> Option<i64> {
    match msg {
        SubscribeReposMessage::Commit(c) => Some(c.seq),
        SubscribeReposMessage::Sync(s) => Some(s.seq),
        SubscribeReposMessage::Identity(i) => Some(i.seq),
        SubscribeReposMessage::Account(a) => Some(a.seq),
        _ => None,
    }
}

async fn sleep_cancellable(token: &CancellationToken, d: Duration) -> bool {
    tokio::select! {
        _ = token.cancelled() => false,
        _ = tokio::time::sleep(d) => true,
    }
}
