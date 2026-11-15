/* Derived from Zeron (MIT, © 2026 Wing) */
use std::future::Future;
use std::sync::Arc;

use tokio::runtime::{Builder, Runtime};

use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_listener::Notifier;
use crate::ffi::ffi_records::{ClientConfig, ConnectionState, PairPreview};
use crate::ffi::ffi_records_inbox::InboxSnapshot;
use crate::ffi::ffi_records_shelf::ShelfRule;
use crate::ffi::ffi_records_usage::UsageIsland;
use crate::ffi::ffi_traits::{ClientListener, CredentialVault};
use crate::session::session_clock::now_ms;
use crate::session::session_core::{Options, Session};
use crate::usage::usage_island::island_view;

#[derive(uniffi::Object)]
pub struct MarkhorClient {
    runtime: Option<Runtime>,
    pub(crate) session: Arc<Session>,
}

fn runtime() -> Result<Runtime, CoreError> {
    Builder::new_multi_thread()
        .worker_threads(2)
        .thread_name("markhor-core")
        .enable_all()
        .build()
        .map_err(|error| CoreError::internal(format!("runtime: {error}")))
}

fn closed() -> CoreError {
    CoreError::internal("the client was closed")
}

impl Drop for MarkhorClient {
    fn drop(&mut self) {
        self.session.stop_stream();

        if let Some(runtime) = self.runtime.take() {
            runtime.shutdown_background();
        }
    }
}

impl MarkhorClient {
    pub(crate) async fn run<T, F>(&self, work: F) -> Result<T, CoreError>
    where
        T: Send + 'static,
        F: Future<Output = Result<T, CoreError>> + Send + 'static,
    {
        let runtime = self.runtime.as_ref().ok_or_else(closed)?;

        runtime
            .spawn(work)
            .await
            .map_err(|error| CoreError::internal(format!("task: {error}")))?
    }

    /* dropping the future stops the work */
    pub(crate) async fn run_abortable<T, F>(&self, work: F) -> Result<T, CoreError>
    where
        T: Send + 'static,
        F: Future<Output = Result<T, CoreError>> + Send + 'static,
    {
        let runtime = self.runtime.as_ref().ok_or_else(closed)?;
        let task = runtime.spawn(work);
        let _stop = StopOnDrop(task.abort_handle());

        task.await
            .map_err(|error| CoreError::internal(format!("task: {error}")))?
    }
}

struct StopOnDrop(tokio::task::AbortHandle);

impl Drop for StopOnDrop {
    fn drop(&mut self) {
        self.0.abort();
    }
}

#[uniffi::export]
impl MarkhorClient {
    #[uniffi::constructor]
    pub fn new(
        config: ClientConfig,
        vault: Arc<dyn CredentialVault>,
        listener: Arc<dyn ClientListener>,
    ) -> Result<Arc<Self>, CoreError> {
        let runtime = runtime()?;
        let notifier = Notifier::new(listener, runtime.handle().clone())?;
        let options = Options {
            user_agent: config.user_agent,
            cache_dir: config.cache_dir,
            allow_loopback_http: config.allow_loopback_http,
        };
        let session = Session::new(runtime.handle().clone(), notifier, vault, options)?;

        Ok(Arc::new(Self {
            runtime: Some(runtime),
            session,
        }))
    }

    #[uniffi::constructor]
    pub fn demo(listener: Arc<dyn ClientListener>) -> Result<Arc<Self>, CoreError> {
        let runtime = runtime()?;
        let notifier = Notifier::new(listener, runtime.handle().clone())?;
        let session = Session::demo(runtime.handle().clone(), notifier)?;

        Ok(Arc::new(Self {
            runtime: Some(runtime),
            session,
        }))
    }

    pub fn pair_preview(&self, link: String) -> Result<PairPreview, CoreError> {
        self.session.preview(&link)
    }

    pub async fn pair_claim(&self, link: String) -> Result<(), CoreError> {
        let session = self.session.clone();

        self.run(async move { session.claim(&link).await }).await
    }

    pub fn unpair(&self) -> Result<(), CoreError> {
        self.session.forget()
    }

    pub fn resume(&self) {
        let Some(runtime) = &self.runtime else {
            return;
        };
        let _guard = runtime.enter();

        self.session.resume();
    }

    pub fn network_changed(&self) {
        let Some(runtime) = &self.runtime else {
            return;
        };
        let _guard = runtime.enter();

        self.session.network_changed();
    }

    /* the client keeps working without a listener */
    pub fn release_listener(&self) {
        self.session.notifier.release();
    }

    pub fn suspend(&self) {
        self.session.suspend();
    }

    pub async fn refresh(&self) -> Result<(), CoreError> {
        let session = self.session.clone();

        self.run(async move { session.refresh().await }).await
    }

    pub fn inbox_snapshot(&self) -> InboxSnapshot {
        self.session.inbox_snapshot()
    }

    pub fn set_shelf_rule(&self, rule: ShelfRule) {
        self.session.set_shelf_rule(rule);
    }

    pub fn usage_island(&self) -> Option<UsageIsland> {
        island_view(&self.session.lock().agents, now_ms())
    }

    pub fn connection_state(&self) -> ConnectionState {
        self.session.lock().connection
    }

    pub fn paired_host(&self) -> Option<String> {
        let state = self.session.lock();
        let origin = &state.pairing.as_ref()?.origin;

        url::Url::parse(origin).ok()?.host_str().map(str::to_owned)
    }
}
