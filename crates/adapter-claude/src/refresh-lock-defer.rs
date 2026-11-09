use super::RefreshLock;

impl RefreshLock {
    /* runs `act` once the refresh settles; false means run it now */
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

#[cfg(test)]
#[path = "refresh-lock-drop-tests.rs"]
mod tests;
