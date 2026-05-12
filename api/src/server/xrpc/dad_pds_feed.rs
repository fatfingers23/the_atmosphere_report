use axum::{Json, Router, extract::State};
use jacquard_axum::{ExtractXrpc, IntoRouter, service_auth::ExtractOptionalServiceAuth};

use crate::{
    lexicon_types::dad_pds::feed::get_news_paper_skeleton::{
        GetNewsPaperSkeletonOutput, GetNewsPaperSkeletonRequest,
    },
    server::xrpc::XrpcErrorResponse,
    state::AppState,
    storage::db,
};

pub fn routes() -> Router<AppState> {
    Router::new().merge(GetNewsPaperSkeletonRequest::into_router::<_, AppState, _>(
        get_news_paper_skeleton,
    ))
}

async fn get_news_paper_skeleton(
    State(state): State<AppState>,
    ExtractOptionalServiceAuth(auth): ExtractOptionalServiceAuth,
    ExtractXrpc(_req): ExtractXrpc<GetNewsPaperSkeletonRequest>,
) -> Result<Json<GetNewsPaperSkeletonOutput<'static>>, XrpcErrorResponse> {
    let auth = auth.ok_or_else(XrpcErrorResponse::auth_missing)?;
    let did = auth.did();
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
    }

    Ok(Json(GetNewsPaperSkeletonOutput {
        cursor: None,
        feed: vec![],
        req_id: None,
    }))
}
