use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use futures::future::BoxFuture;
use tokio::sync::OnceCell;
use tokio::time::Instant;

use crate::op_error::OpError;
use crate::secrets::mask_fields::agent_secrets;
use crate::secrets::mask_stream::SecretMask;
use crate::secrets::project_env::project_env;

pub type Lookup =
    Box<dyn Fn(String) -> BoxFuture<'static, Result<SecretMask, OpError>> + Send + Sync>;

type Shared = Arc<OnceCell<Result<SecretMask, String>>>;

/* one lookup per project, dropped after the pass */
pub struct RecoverySecrets {
    lookup: Lookup,
    deadline: Instant,
    roots: Mutex<HashMap<String, Shared>>,
}

impl RecoverySecrets {
    pub fn new(lookup: Lookup, budget: Duration) -> Self {
        Self {
            lookup,
            deadline: Instant::now() + budget,
            roots: Mutex::default(),
        }
    }

    pub fn projects(budget: Duration) -> Self {
        Self::new(
            Box::new(|root| {
                Box::pin(async move { Ok(agent_secrets(project_env(&root).await?.hidden())) })
            }),
            budget,
        )
    }

    pub async fn of(&self, root: &str) -> Result<SecretMask, String> {
        let cell = self
            .roots
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .entry(root.to_owned())
            .or_default()
            .clone();

        cell.get_or_init(|| self.look_up(root)).await.clone()
    }

    async fn look_up(&self, root: &str) -> Result<SecretMask, String> {
        match tokio::time::timeout_at(self.deadline, (self.lookup)(root.to_owned())).await {
            Ok(Ok(mask)) => Ok(mask),
            Ok(Err(error)) => Err(error.to_string()),
            Err(_) => Err("secret lookup passed the recovery budget".to_owned()),
        }
    }
}

#[cfg(test)]
#[path = "run-recovery-secrets-tests.rs"]
mod tests;
