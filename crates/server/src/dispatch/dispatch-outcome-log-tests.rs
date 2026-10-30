use std::fmt::Debug;
use std::sync::{Arc, Mutex};

use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Id, Record};
use tracing::{Event, Metadata, Subscriber};

use super::*;

struct Capture(Arc<Mutex<String>>);

struct Fields(String);

impl Visit for Fields {
    fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
        self.0.push_str(&format!("{}={value:?} ", field.name()));
    }
}

impl Subscriber for Capture {
    fn enabled(&self, _: &Metadata<'_>) -> bool {
        true
    }

    fn new_span(&self, _: &Attributes<'_>) -> Id {
        Id::from_u64(1)
    }

    fn record(&self, _: &Id, _: &Record<'_>) {}

    fn record_follows_from(&self, _: &Id, _: &Id) {}

    fn event(&self, event: &Event<'_>) {
        let mut fields = Fields(String::new());

        event.record(&mut fields);

        if let Ok(mut log) = self.0.lock() {
            log.push_str(&fields.0);
        }
    }

    fn enter(&self, _: &Id) {}

    fn exit(&self, _: &Id) {}
}

fn logged(outcome: &RunOutcome) -> String {
    let log = Arc::new(Mutex::new(String::new()));

    tracing::subscriber::with_default(Capture(log.clone()), || {
        log_run_end(RunId::new_v7(), outcome);
    });

    log.lock().map(|log| log.clone()).unwrap_or_default()
}

#[test]
fn a_run_end_logs_its_class_and_never_the_agents_words() {
    let failed = RunOutcome::Ended {
        status: RunEndStatus::Failed,
        error: Some("bad token=sk-live-abc123 for the account".to_owned()),
        reason: Some(EndReason::SignedOut),
    };
    let unknown = RunOutcome::Unknown {
        reason: "agent said sk-live-abc123".to_owned(),
    };

    let failed_log = logged(&failed);

    assert!(failed_log.contains("Failed"), "{failed_log}");
    assert!(failed_log.contains("SignedOut"), "{failed_log}");
    assert!(failed_log.contains("has_error=true"), "{failed_log}");

    for log in [failed_log, logged(&unknown)] {
        assert!(!log.contains("sk-live"), "logged the error text: {log}");
        assert!(!log.contains("account"), "logged the error text: {log}");
    }
}
