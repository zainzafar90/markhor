use super::{RefreshLock, SETTLE_MAX};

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

        runtime.spawn(async move {
            if tokio::time::timeout(SETTLE_MAX + SETTLE_MAX, child.wait())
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
