use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use axum::http::Uri;

use crate::access::rate_limit_keyed::KeyedLimiter;
use crate::push::delivery::{Delivery, SEND_TIMEOUT, deliver};
use crate::push::encrypt::push_request;
use crate::push::notice::PushNotice;
use crate::push::ownership::authorized;
use crate::push::presence::Presence;
use crate::push::store::{StoredSubscription, clear_subscriptions, prune_gone};
use crate::push::vapid_key::{VapidKey, load_or_create_vapid_key};
use crate::store::handle::Store;

pub struct PushHub {
    pub key: VapidKey,
    pub presence: Presence,
    pub presence_limiter: KeyedLimiter,
    pub store: Store,
    client: reqwest::Client,
    data_dir: PathBuf,
}

impl PushHub {
    pub async fn open(data_dir: &Path, store: Store) -> Result<Arc<Self>, String> {
        let loaded = load_or_create_vapid_key(data_dir)?;

        if loaded.created {
            let cleared = store
                .write(|tx| clear_subscriptions(tx))
                .await
                .map_err(|error| format!("cannot clear old subscriptions: {error}"))?;

            tracing::info!(cleared, "created push key; old subscriptions cleared");
        }

        let client = reqwest::Client::builder()
            .timeout(SEND_TIMEOUT)
            .build()
            .map_err(|error| format!("cannot build push client: {error}"))?;

        Ok(Arc::new(Self {
            key: loaded.key,
            presence: Presence::default(),
            presence_limiter: KeyedLimiter::new(),
            client,
            store,
            data_dir: data_dir.to_path_buf(),
        }))
    }

    /* fire and forget; failures are logged */
    pub fn send(self: &Arc<Self>, subscription: StoredSubscription, notice: PushNotice) {
        let hub = self.clone();

        tokio::spawn(async move {
            let host = host_of(&subscription.target.endpoint);
            let build = || {
                now_unix()
                    .and_then(|now| push_request(&hub.key, &subscription.target, &notice, now))
            };

            let allowed = || authorized(&hub.store, &hub.data_dir, &subscription);

            match deliver(&hub.client, build, allowed).await {
                Delivery::Delivered => {
                    tracing::debug!(%host, "push delivered");
                }
                Delivery::Gone => hub.prune(subscription, &host).await,
                Delivery::GaveUp(reason) => {
                    tracing::warn!(%host, %reason, "push not delivered");
                }
                Delivery::Cancelled => {
                    tracing::debug!(%host, "push subscription no longer authorized")
                }
            }
        });
    }

    async fn prune(&self, gone: StoredSubscription, host: &str) {
        let id = gone.subscription_id;

        match self.store.write(move |tx| prune_gone(tx, &gone)).await {
            Ok(removed) => tracing::info!(%host, %id, removed, "push subscription expired"),
            Err(error) => tracing::warn!(%host, %id, %error, "cannot prune push subscription"),
        }
    }
}

/* endpoint path is a capability; log host */
fn host_of(endpoint: &str) -> String {
    endpoint
        .parse::<Uri>()
        .ok()
        .and_then(|uri| uri.host().map(str::to_owned))
        .unwrap_or_else(|| "unknown".to_owned())
}

fn now_unix() -> Result<u64, String> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .map_err(|_| "system clock is before 1970".to_owned())
}
