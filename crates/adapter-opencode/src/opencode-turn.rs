use markhor_contract::adapter::{
    AdapterEvent, ApprovalDecision, QuestionAnswer, SteerInput, TurnEndStatus, TurnRequest,
};
use markhor_contract::ids::NativeSessionId;
use markhor_contract::run_end::RunNotice;
use serde_json::Value;
use tokio::sync::{mpsc, watch};

use crate::adapter::Timeouts;
use crate::bus::Native;
use crate::command_api::command_for;
use crate::command_turn_ref::command_floor;
use crate::context_window::{context_window, fill_event};
use crate::drive::{Driver, Outcome};
use crate::ending::{TurnEnd, native_end};
use crate::fresh_start::FreshStart;
use crate::interrupt::became_true;
use crate::model_list::PROBE_LIMIT;
use crate::prompt_api::first_input;
use crate::server::Starting;
use crate::setup::{Prepared, prepare};

pub struct TurnSetup {
    pub request: TurnRequest,
    pub rules: Vec<Value>,
    /* checked before the turn starts */
    pub files: Vec<Value>,
    pub server: Starting,
    pub events: mpsc::Sender<AdapterEvent>,
    pub interrupt: watch::Receiver<bool>,
    pub decisions: mpsc::Receiver<ApprovalDecision>,
    pub answers: mpsc::Receiver<QuestionAnswer>,
    pub steers: mpsc::Receiver<SteerInput>,
    pub shutdown: watch::Receiver<()>,
    pub timeouts: Timeouts,
}

pub async fn run_turn(setup: TurnSetup) {
    let TurnSetup {
        request,
        rules,
        files,
        server,
        events,
        mut interrupt,
        decisions,
        answers,
        steers,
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
        lease: _lease,
        stream,
        api,
        model,
        lost,
        fresh_model,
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

    let command = match command_for(&api, &request, &files).await {
        Ok(command) => command,
        Err(reason) => {
            send_end(&events, TurnEnd::new(TurnEndStatus::Failed, Some(reason))).await;

            return;
        }
    };
    let floor = command_floor(&api, command.is_some()).await;
    let (prompt, steering) = first_input(&api, &request, files.clone(), command.clone(), steers);
    let mut driver = Driver::new(
        api,
        live,
        events,
        (interrupt, shutdown, decisions, answers),
        timeouts,
        prompt,
        steering,
    );

    driver.fresh = fresh_model.map(|model| FreshStart {
        request: request.clone(),
        rules,
        files,
        model,
    });
    driver.expect(&request, command.as_ref());
    driver.command_before = floor;
    driver.trigger_mcp();

    let outcome = driver.drive(stream).await;

    finish(driver, outcome, &model).await;
}

async fn finish(mut driver: Driver, outcome: Outcome, model: &str) {
    driver.cancel_stranded_steers().await;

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
                let end = native_end(native, driver.facts.interrupted);

                Some(driver.stop_confirmed(end, true).await)
            }
        }
        Outcome::Rejected(reason) => Some(TurnEnd::new(TurnEndStatus::Failed, Some(reason))),
        Outcome::NoResult(reason) => Some(driver.lost_end(reason).await),
        Outcome::InterruptTimedOut => Some(driver.interrupted_end().await),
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
