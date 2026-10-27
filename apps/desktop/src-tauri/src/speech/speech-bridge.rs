use std::cell::RefCell;
use std::sync::Arc;

use tauri::{AppHandle, Manager};

use crate::speech::event::{Event, Failure, Reason, page_call};
use crate::speech::session::{Lease, Speech};
use crate::speech::take::{Sink, Take, open};

thread_local! {
    /* the native objects stay on the main thread */
    static TAKE: RefCell<Option<(u64, Take)>> = const { RefCell::new(None) };
}

pub fn unavailable(message: &str) -> Failure {
    Failure::new(Reason::Unavailable, message)
}

pub fn on_main(app: &AppHandle, job: impl FnOnce() + Send + 'static) -> Result<(), Failure> {
    app.run_on_main_thread(job).map_err(|error| {
        log::warn!("cannot reach the main thread: {error}");
        unavailable("Dictation could not reach the app")
    })
}

/* only the page the take started in may hear it */
fn deliver(app: &AppHandle, label: &str, lease: Lease, event: &Event) {
    if !app.state::<Speech>().in_page(label, lease.page) {
        log::info!("dropped a dictation message for a page that is gone");
        return;
    }

    let Some(window) = app.get_webview_window(label) else {
        log::warn!("dictation window {label} is gone");
        return;
    };

    match page_call(event, lease.id) {
        Ok(script) => {
            if let Err(error) = window.eval(script) {
                log::warn!("cannot send dictation to the page: {error}");
            }
        }
        Err(error) => log::warn!("cannot encode a dictation message: {error}"),
    }
}

/* the page hears only the current take, and one ending */
pub fn sink_for(app: &AppHandle, label: String, lease: Lease) -> Sink {
    let app = app.clone();

    Arc::new(move |event| {
        let speech = app.state::<Speech>();
        let live = if event.ends_take() {
            speech.finish(lease.id)
        } else {
            speech.is_current(lease.id)
        };

        if !live {
            return;
        }

        deliver(&app, &label, lease, &event);

        if event.ends_take()
            && let Err(failure) = on_main(&app, move || drop_take(lease.id))
        {
            log::warn!("cannot release dictation: {}", failure.message);
        }
    })
}

/* the deadline: neither the mic nor the lease outlives it */
pub fn force_end(app: &AppHandle, label: &str, lease: Lease) {
    if !app.state::<Speech>().finish(lease.id) {
        return;
    }

    log::warn!("dictation hit its deadline; closing the microphone");

    let failure = Failure::new(Reason::Unavailable, "Dictation timed out");

    deliver(app, label, lease, &Event::Failed(failure));

    if let Err(failure) = on_main(app, move || drop_take(lease.id)) {
        log::warn!("cannot release dictation: {}", failure.message);
    }
}

/* main thread: closes the mic of this take, if it is still held */
pub fn drop_take(id: u64) {
    TAKE.with(|slot| {
        let mut slot = slot.borrow_mut();

        if slot.as_ref().is_some_and(|(held, _)| *held == id)
            && let Some((_, take)) = slot.take()
        {
            take.cancel();
        }
    });
}

/* false: nothing is open yet, e.g. permission is still pending */
pub fn stop_take(id: u64) -> bool {
    TAKE.with(|slot| {
        if let Some((held, take)) = slot.borrow().as_ref()
            && *held == id
        {
            take.stop();
            return true;
        }

        false
    })
}

/* main thread: a cancel or denial may have ended this take already */
pub fn open_take(app: &AppHandle, id: u64, language: Option<String>, sink: Sink) {
    if !app.state::<Speech>().is_current(id) {
        return;
    }

    match open(language.as_deref(), Arc::clone(&sink)) {
        Ok(take) => TAKE.with(|slot| *slot.borrow_mut() = Some((id, take))),
        Err(failure) => sink(Event::Failed(failure)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stopping_with_no_open_take_says_so_so_the_deadline_can_end_the_lease() {
        assert!(!stop_take(9));
    }
}
