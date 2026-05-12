use axum::{Json, extract::State};
use jacquard_axum::{ExtractXrpc, service_auth::ExtractOptionalServiceAuth};

use crate::{
    lexicon_types::dad_pds::feed::get_news_paper_skeleton::{
        GetNewsPaperSkeletonRequest, GetNewsPaperSkeletonResponse,
    },
    server::xrpc::XrpcErrorResponse,
    state::AppState,
};

async fn get_news_paper_skeleton(
    State(state): State<AppState>,
    ExtractOptionalServiceAuth(auth): ExtractOptionalServiceAuth,
    ExtractXrpc(_req): ExtractXrpc<GetNewsPaperSkeletonRequest>,
) -> Result<Json<GetNewsPaperSkeletonResponse>, XrpcErrorResponse> {
    let auth = auth.ok_or_else(XrpcErrorResponse::auth_missing)?;
    let did = auth.did();
    log::info!("{did:?}");
    Err(XrpcErrorResponse::internal_server_error())
}
