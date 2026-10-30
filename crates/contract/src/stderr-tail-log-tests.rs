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

#[tokio::test]
async fn a_stderr_line_is_never_written_to_the_log() {
    let log = Arc::new(Mutex::new(String::new()));
    let guard = tracing::subscriber::set_default(Capture(log.clone()));
    let bytes: &[u8] = b"token=sk-live-abc123 leaked\nsecond secret line\n";
    let tail = StderrTail::default();

    drain_stderr(bytes, tail.clone(), "test").await;
    drop(guard);

    let logged = log.lock().map(|log| log.clone()).unwrap_or_default();

    assert!(logged.contains("bytes="), "nothing was logged: {logged}");

    for secret in ["sk-live", "leaked", "secret line"] {
        assert!(!logged.contains(secret), "logged {secret}: {logged}");
    }

    assert!(tail.text().is_some_and(|text| text.contains("second")));
}
