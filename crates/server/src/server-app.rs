use std::path::PathBuf;
use std::sync::Arc;

use tokio::sync::{Notify, watch};
use zenro_contract::ids::EnvironmentId;

use crate::access::rate_limit::RateLimiter;
use crate::access::token::AccessToken;
use crate::command::submit::SubmitContext;
use crate::store::handle::Store;

pub struct App {
    pub store: Store,
    pub data_dir: PathBuf,
    pub submit: SubmitContext,
    pub scheduler: Arc<Notify>,
    pub token: AccessToken,
    pub limiter: RateLimiter,
    pub shutdown: watch::Receiver<bool>,
}

impl App {
    pub fn environment_id(&self) -> EnvironmentId {
        self.store.meta().environment_id
    }
}
