use axum::{Json, extract::State};
use jacquard_axum::{ExtractXrpc, service_auth::ExtractOptionalServiceAuth};

use crate::{
    lexicon_types::dad_pds::feed::get_news_paper_skeleton::{
        GetNewsPaperSkeletonRequest, GetNewsPaperSkeletonResponse,
    },
    server::xrpc::XrpcErrorResponse,
    state::AppState,
    storage::db,
};

async fn get_news_paper_skeleton(
    State(state): State<AppState>,
    ExtractOptionalServiceAuth(auth): ExtractOptionalServiceAuth,
    ExtractXrpc(_req): ExtractXrpc<GetNewsPaperSkeletonRequest>,
) -> Result<Json<GetNewsPaperSkeletonResponse>, XrpcErrorResponse> {
    let auth = auth.ok_or_else(XrpcErrorResponse::auth_missing)?;
    let did = auth.did();
    log::info!("{did:?}");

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

    Err(XrpcErrorResponse::internal_server_error())
}
