use std::sync::atomic::Ordering;

use super::{RefreshLock, SETTLE_MAX};
use crate::group::signal_group;

impl RefreshLock {
    /* runs act after refresh settles; false: run now */
    pub(crate) fn defer_while_held(&self, act: impl FnOnce() + Send + 'static) -> bool {
        let Ok(runtime) = tokio::runtime::Handle::try_current() else {
            return false;
        };

        if !self.held() {
            return false;
        }

        let refresh = self.clone();

        runtime.spawn(async move {
            refresh.settle().await;
            act();
        });

        true
    }
}

impl RefreshLock {
    /* while held, the child, stdin and pid outlive the drop */
    pub(crate) fn retain_while_held(&self, mut child: tokio::process::Child) {
        let Ok(runtime) = tokio::runtime::Handle::try_current() else {
            return;
        };

        if !self.held() {
            return;
        }

        let Some(id) = child.id().and_then(|pid| libc::pid_t::try_from(pid).ok()) else {
            return;
        };
        let refresh = self.clone();

        self.retained.store(true, Ordering::SeqCst);
        runtime.spawn(async move {
            refresh.settle().await;
            signal_group(id, libc::SIGKILL);

            if tokio::time::timeout(SETTLE_MAX, child.wait())
                .await
                .is_err()
            {
                tracing::warn!("held claude process outlived its group");
            }
        });
    }
}

#[cfg(test)]
#[path = "refresh-lock-drop-tests.rs"]
mod tests;
