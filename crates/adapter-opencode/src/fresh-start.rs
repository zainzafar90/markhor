use markhor_contract::adapter::{AdapterEvent, TurnRequest};
use markhor_contract::ids::NativeSessionId;
use markhor_contract::run_end::RunNotice;
use serde_json::Value;

use crate::drive::{Driver, Outcome};
use crate::history_read::session_missing;
use crate::http::Reply;
use crate::normalize::Normalizer;
use crate::session_api::create_session;
use crate::setup::session_api;
use crate::turn_controls::agent_switch;

/* inputs to begin the turn again */
pub struct FreshStart {
    pub request: TurnRequest,
    pub rules: Vec<Value>,
    pub files: Vec<Value>,
    pub model: Value,
}

impl Driver {
    /* tagged 404: prompt was never stored */
    pub(crate) fn session_vanished(&self, reply: &Reply) -> bool {
        self.fresh.is_some() && session_missing(reply.status, &reply.json())
    }

    /* once only; next 404 is rejected */
    pub(crate) async fn start_fresh(&mut self) -> Option<Outcome> {
        let fresh = self.fresh.take()?;

        tracing::warn!(session = %self.api.session, "opencode lost the session after lookup; starting fresh");

        let created = create_session(
            &self.live.endpoint,
            &fresh.request.cwd,
            Some(fresh.model.clone()),
            &fresh.rules,
            self.timeouts.request,
        )
        .await;
        let info = match created {
            Ok(info) => info,
            Err(reason) => return Some(Outcome::Rejected(reason)),
        };

        let api = session_api(&self.live, &info.id, &fresh.request, &self.timeouts);
        let switch = agent_switch(fresh.request.controls.plan, info.agent.as_deref());

        if let Some(agent) = switch
            && let Err(reason) = api.set_agent(agent).await
        {
            return Some(Outcome::Rejected(reason));
        }

        let model = fresh
            .request
            .model
            .clone()
            .or(info.model)
            .unwrap_or_else(|| "unknown".to_owned());
        let started = AdapterEvent::SessionStarted {
            native_session_id: NativeSessionId(api.session.clone()),
            model,
        };

        for event in [AdapterEvent::Notice(RunNotice::context_lost()), started] {
            if self.events.send(event).await.is_err() {
                return Some(Outcome::ConsumerGone);
            }
        }

        let prompt = api
            .clone()
            .prompt(fresh.request.text, fresh.request.run_id, fresh.files);

        self.normalizer = Normalizer::new(&api.session);
        self.prompt = Some(tokio::spawn(prompt));
        self.api = api;

        None
    }
}
