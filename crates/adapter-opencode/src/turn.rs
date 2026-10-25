use serde_json::Value;
use tokio::sync::{mpsc, watch};
use zenro_contract::adapter::{
    AdapterEvent, ApprovalDecision, QuestionAnswer, TurnEndStatus, TurnRequest,
};
use zenro_contract::ids::NativeSessionId;
use zenro_contract::run_end::RunNotice;

use crate::adapter::Timeouts;
use crate::bus::Native;
use crate::context_window::{context_window, fill_event};
use crate::drive::{Driver, Outcome, became_true};
use crate::ending::{TurnEnd, end_without_result, native_end};
use crate::model_list::PROBE_LIMIT;
use crate::prompt_id::prompt_message_id;
use crate::server::Starting;
use crate::setup::{Prepared, prepare};

pub struct TurnSetup {
    pub request: TurnRequest,
    pub rules: Vec<Value>,
    pub server: Starting,
    pub events: mpsc::Sender<AdapterEvent>,
    pub interrupt: watch::Receiver<bool>,
    pub decisions: mpsc::Receiver<ApprovalDecision>,
    pub answers: mpsc::Receiver<QuestionAnswer>,
    pub shutdown: watch::Receiver<()>,
    pub timeouts: Timeouts,
}

pub async fn run_turn(setup: TurnSetup) {
    let TurnSetup {
        request,
        rules,
        server,
        events,
        mut interrupt,
        decisions,
        answers,
        mut shutdown,
        timeouts,
    } = setup;

    let prepared = tokio::select! {
        prepared = prepare(server, &request, &rules, &timeouts) => prepared,
        true = became_true(&mut interrupt) => {
            send_end(&events, TurnEnd::new(TurnEndStatus::Interrupted, None)).await;

            return;
        }
        _ = events.closed() => return,
        Err(_) = shutdown.changed() => {
            send_end(&events, adapter_gone()).await;

            return;
        }
    };

    let Prepared {
        live,
        stream,
        api,
        model,
        lost,
    } = match prepared {
        Ok(prepared) => prepared,
        Err(reason) => {
            send_end(&events, TurnEnd::new(TurnEndStatus::Failed, Some(reason))).await;

            return;
        }
    };

    if lost && !send(&events, AdapterEvent::Notice(RunNotice::context_lost())).await {
        return;
    }

    let started = AdapterEvent::SessionStarted {
        native_session_id: NativeSessionId(api.session.clone()),
        model: model.clone(),
    };

    if !send(&events, started).await {
        return;
    }

    let prompt = if request.compacts() {
        tokio::spawn(api.clone().compact())
    } else {
        let id = prompt_message_id(request.run_id);

        tokio::spawn(api.clone().prompt(request.text.clone(), id))
    };
    let mut driver = Driver::new(
        api,
        live,
        events,
        (interrupt, shutdown, decisions, answers),
        timeouts,
        prompt,
    );
    let outcome = driver.drive(stream).await;

    finish(driver, outcome, &model).await;
}

async fn finish(mut driver: Driver, outcome: Outcome, model: &str) {
    let adapter_dropped = driver.shutdown.has_changed().is_err();

    let outcome = match outcome {
        Outcome::NoResult(_) if adapter_dropped => Outcome::AdapterGone,
        other => other,
    };

    let end = match outcome {
        Outcome::Native(native) => {
            if matches!(native, Native::GaveUp(_)) {
                Some(driver.stop_retrying(native).await)
            } else {
                Some(native_end(native, driver.facts.interrupted))
            }
        }
        Outcome::Rejected(reason) => Some(TurnEnd::new(TurnEndStatus::Failed, Some(reason))),
        Outcome::NoResult(reason) => {
            driver.resolve_prompt().await;
            driver.interrupt_native();

            let mut end = end_without_result(driver.facts, reason);

            if driver.live.is_gone() {
                end.error = end
                    .error
                    .map(|error| driver.live.diagnostics.explain(&error));
            }

            Some(end)
        }
        Outcome::InterruptTimedOut => Some(TurnEnd::new(TurnEndStatus::Interrupted, None)),
        Outcome::AdapterGone => Some(adapter_gone()),
        Outcome::ConsumerGone => {
            driver.interrupt_native();

            None
        }
    };

    let Some(end) = end else {
        return;
    };

    if let Some(usage) = driver.normalizer.total_usage()
        && !send(&driver.events, AdapterEvent::Usage(usage)).await
    {
        return;
    }

    if let Some(used) = driver.normalizer.last_fill {
        let window = context_window(&driver.api.endpoint, model, PROBE_LIMIT).await;

        if !send(&driver.events, fill_event(used, window)).await {
            return;
        }
    }

    send_end(&driver.events, end).await;
}

async fn send_end(events: &mpsc::Sender<AdapterEvent>, end: TurnEnd) {
    for event in end.into_events() {
        if !send(events, event).await {
            return;
        }
    }
}

fn adapter_gone() -> TurnEnd {
    TurnEnd::new(
        TurnEndStatus::Interrupted,
        Some("adapter shut down".to_owned()),
    )
}

async fn send(events: &mpsc::Sender<AdapterEvent>, event: AdapterEvent) -> bool {
    let sent = events.send(event).await.is_ok();

    if !sent {
        tracing::debug!("opencode turn event after its receiver closed");
    }

    sent
}
