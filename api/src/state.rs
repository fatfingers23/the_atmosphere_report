use std::sync::Arc;

use jacquard::client::credential_session::SessionKey;
use jacquard::client::{AtpSession, CredentialAgent, MemorySessionStore};
use jacquard::{prelude::JacquardResolver, types::did::Did};
use jacquard_axum::service_auth::{ServiceAuth, ServiceAuthConfig};

use crate::storage::cache::CacheRef;

pub type AppAgent = CredentialAgent<MemorySessionStore<SessionKey, AtpSession>, JacquardResolver>;

#[derive(Clone)]
pub struct AppState {
    pub service_auth: ServiceAuthConfig<JacquardResolver>,
    pub reqwest_client: reqwest::Client,
    pub agent: Arc<AppAgent>,
    pub resolver: JacquardResolver,
    pub constellation_host: String,
    pub cache: CacheRef,
    pub db: sqlx::SqlitePool,
}

impl ServiceAuth for AppState {
    type Resolver = JacquardResolver;

    fn service_did(&self) -> &Did<'_> {
        ServiceAuth::service_did(&self.service_auth)
    }

    fn resolver(&self) -> &Self::Resolver {
        ServiceAuth::resolver(&self.service_auth)
    }

    fn require_lxm(&self) -> bool {
        ServiceAuth::require_lxm(&self.service_auth)
    }
}
