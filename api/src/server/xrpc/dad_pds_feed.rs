use crate::{
    lexicon_types::dad_pds::feed::get_news_paper_skeleton::{
        GetNewsPaperSkeletonOutput, GetNewsPaperSkeletonRequest,
    },
    server::xrpc::XrpcErrorResponse,
    state::AppState,
    storage::db,
};
use axum::{Json, Router, extract::State};
use jacquard::{prelude::IdentityResolver, types::did::Did};
use jacquard_api::{
    app_bsky::{feed::SkeletonFeedPost, graph::follow::Follow},
    com_atproto::repo::list_records::ListRecords,
};
use jacquard_axum::{ExtractXrpc, IntoRouter, service_auth::ExtractOptionalServiceAuth};
use jacquard_common::{
    CowStr, IntoStatic,
    types::{aturi::AtUri, ident::AtIdentifier, nsid::Nsid, value::from_data},
    xrpc::XrpcExt,
};
use jacquard_identity::JacquardResolver;
use sqlx::SqlitePool;

pub fn routes() -> Router<AppState> {
    Router::new().merge(GetNewsPaperSkeletonRequest::into_router::<_, AppState, _>(
        get_news_paper_skeleton,
    ))
}

async fn get_news_paper_skeleton(
    State(state): State<AppState>,
    // ExtractOptionalServiceAuth(auth): ExtractOptionalServiceAuth,
    ExtractXrpc(req): ExtractXrpc<GetNewsPaperSkeletonRequest>,
) -> Result<Json<GetNewsPaperSkeletonOutput<'static>>, XrpcErrorResponse> {
    // let auth = auth.ok_or_else(XrpcErrorResponse::auth_missing)?;
    // let did = auth.did();
    let did = match req.feed {
        AtIdentifier::Did(did) => did,
        AtIdentifier::Handle(handle) => todo!(),
    };
    log::info!("This is me {did:?}");

    let did_str = did.as_str();
    let existing = db::get_logged_in_user(&state.db, did_str)
        .await
        .map_err(|err| {
            log::error!("failed to look up logged_in_user {did_str}: {err}");
            XrpcErrorResponse::internal_server_error()
        })?;
    if existing.is_none() {
        db::insert_logged_in_user(&state.db, did_str, "")
            .await
            .map_err(|err| {
                log::error!("failed to insert logged_in_user {did_str}: {err}");
                XrpcErrorResponse::internal_server_error()
            })?;

        let resolver = state.resolver.clone();
        let pool = state.db.clone();
        let did_owned: Did<'static> = did.clone();
        tokio::spawn(async move {
            if let Err(e) = backfill_follows(&resolver, &pool, &did_owned).await {
                log::warn!("backfill_follows failed for {}: {e}", did_owned.as_str());
            }
        });
    }

    let cursor = req.cursor.as_deref().and_then(|s| s.parse::<i64>().ok());
    let limit = req.limit.unwrap_or(50).clamp(1, 100);

    let rows = db::list_feed_for_user(&state.db, did_str, cursor, limit)
        .await
        .map_err(|err| {
            log::error!("list_feed_for_user failed for {did_str}: {err}");
            XrpcErrorResponse::internal_server_error()
        })?;

    let next_cursor = if (rows.len() as i64) == limit {
        rows.last().map(|r| CowStr::from(r.rowid.to_string()))
    } else {
        None
    };

    let feed = rows
        .into_iter()
        .map(|r| SkeletonFeedPost {
            post: AtUri::new_owned(r.at_uri).expect("feed table contains valid at-uris"),
            feed_context: None,
            reason: None,
            extra_data: Default::default(),
        })
        .collect();
    let idk = GetNewsPaperSkeletonOutput {
        cursor: next_cursor,
        feed,
        req_id: None,
    };
    log::info!("{idk:?}");
    Ok(Json(idk))
}

async fn backfill_follows(
    resolver: &JacquardResolver,
    pool: &SqlitePool,
    did: &Did<'_>,
) -> anyhow::Result<()> {
    let pds_uri = resolver.pds_for_did(did).await?;
    let user_did = did.as_str();
    let collection: Nsid<'static> = Nsid::new_static("app.bsky.graph.follow")
        .map_err(|e| anyhow::anyhow!("invalid nsid: {e:?}"))?;
    let repo: AtIdentifier<'static> = AtIdentifier::from(did.clone().into_static());

    let mut cursor: Option<String> = None;
    let mut total: u64 = 0;

    loop {
        let req = ListRecords {
            collection: collection.clone(),
            cursor: cursor.as_deref().map(jacquard_common::CowStr::from),
            limit: Some(100),
            repo: repo.clone(),
            reverse: None,
        };

        let response = resolver
            .xrpc(pds_uri.clone())
            .send(&req)
            .await
            .map_err(|e| anyhow::anyhow!("listRecords send failed: {e}"))?;

        let output = response
            .parse()
            .map_err(|e| anyhow::anyhow!("listRecords parse failed: {e:?}"))?;

        for record in &output.records {
            match from_data::<Follow<'_>>(&record.value) {
                Ok(follow) => {
                    let subject = follow.subject.as_str();
                    if let Err(e) = db::insert_relationship(pool, user_did, subject).await {
                        log::warn!(
                            "insert_relationship failed user={user_did} follows={subject}: {e}"
                        );
                    } else {
                        total += 1;
                    }
                }
                Err(e) => {
                    log::debug!(
                        "failed to decode follow record {}: {e:?}",
                        record.uri.as_str()
                    );
                }
            }
        }

        match output.cursor.as_deref() {
            Some(c) if !c.is_empty() => cursor = Some(c.to_string()),
            _ => break,
        }
    }

    log::info!("backfill_follows: user={user_did} inserted={total}");
    Ok(())
}
