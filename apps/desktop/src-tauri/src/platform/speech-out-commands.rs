use serde_json::json;
use tauri::{State, Webview};

use crate::platform::speech_out::SpeechOut;
use crate::platform::speech_voice::{Ended, SpeechError, say_command, words_per_minute};
use crate::shell::state::Shell;
use crate::speech::commands::from_server_page;
use crate::speech::event::{Failure, Reason};

fn refuse(error: &SpeechError) -> Failure {
    Failure::new(Reason::Unavailable, error.message())
}

/* the text is JSON, so it cannot break out of the call */
pub fn speech_page_call(ended: &Ended) -> String {
    let event = match ended {
        Ended::Finished => json!({ "kind": "ended" }),
        Ended::Failed(message) => json!({ "kind": "failed", "message": message }),
    };

    format!("window.__markhorShell?.speechEvent({event})")
}

fn deliver(webview: &Webview, ended: &Ended) {
    if let Err(error) = webview.eval(speech_page_call(ended)) {
        log::warn!("cannot send speech to the page: {error}");
    }
}

/* the reply text reaches the macOS voice and goes nowhere else */
#[tauri::command]
pub fn speech_speak(
    webview: Webview,
    speech: State<'_, SpeechOut>,
    shell: State<'_, Shell>,
    text: String,
    rate: f32,
) -> Result<(), Failure> {
    if !from_server_page(&webview, &shell) {
        return Err(Failure::new(
            Reason::Unavailable,
            "Reading aloud is only for Markhor's own page",
        ));
    }

    let wpm = words_per_minute(rate).map_err(|error| refuse(&error))?;
    let page = webview.clone();

    speech
        .speak(say_command(wpm), &text, move |ended| deliver(&page, &ended))
        .map_err(|error| refuse(&error))
}

#[tauri::command]
pub fn speech_pause(speech: State<'_, SpeechOut>) -> Result<(), Failure> {
    speech.pause().map_err(|error| refuse(&error))
}

#[tauri::command]
pub fn speech_resume(speech: State<'_, SpeechOut>) -> Result<(), Failure> {
    speech.resume().map_err(|error| refuse(&error))
}

/* nothing more reaches the page after this */
#[tauri::command]
pub fn speech_stop(speech: State<'_, SpeechOut>) {
    speech.stop();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_finished_reading_reaches_the_page_as_an_ended_message() {
        assert_eq!(
            speech_page_call(&Ended::Finished),
            r#"window.__markhorShell?.speechEvent({"kind":"ended"})"#
        );
    }

    #[test]
    fn a_failure_message_cannot_close_the_call_and_run_script() {
        let said = speech_page_call(&Ended::Failed("x'); alert(1); ('\"".to_owned()));

        assert!(said.starts_with("window.__markhorShell?.speechEvent({\"kind\":\"failed\""));
        assert_eq!(said.matches("speechEvent(").count(), 1);
        assert!(said.ends_with("\"})"));
    }

    #[test]
    fn the_page_bridge_and_the_app_agree_on_every_speech_command() {
        let bridge = include_str!("../window/page-bridge.js");
        let app = include_str!("../desktop-app.rs");
        let build = include_str!("../../build.rs");
        let connect = include_str!("../shell/server-attach.rs");

        assert!(bridge.contains("shell.speechEvent = "));

        for command in [
            "speech_speak",
            "speech_pause",
            "speech_resume",
            "speech_stop",
        ] {
            let permission = format!("allow-{}", command.replace('_', "-"));

            assert!(
                bridge.contains(&format!("\"{command}\"")),
                "bridge: {command}"
            );
            assert!(app.contains(command), "handler: {command}");
            assert!(
                build.contains(&format!("\"{command}\"")),
                "build: {command}"
            );
            assert!(connect.contains(&permission), "capability: {permission}");
        }
    }
}
