use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Reason {
    Denied,
    Busy,
    UnsupportedLanguage,
    NoSpeech,
    Unavailable,
}

/* what a rejected command hands the page */
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Failure {
    pub reason: Reason,
    pub message: String,
}

impl Failure {
    pub fn new(reason: Reason, message: impl Into<String>) -> Self {
        Self {
            reason,
            message: message.into(),
        }
    }
}

/* one message to the page; the page reads `kind` */
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Event {
    Listening,
    Level { level: f32 },
    Partial { text: String },
    Final { text: String },
    Failed(Failure),
}

impl Event {
    /* nothing follows these two */
    pub fn ends_take(&self) -> bool {
        matches!(self, Self::Final { .. } | Self::Failed(_))
    }
}

/* the text is JSON, so it cannot break out of the call; `take` lets the page drop strays */
pub fn page_call(event: &Event, take: u64) -> Result<String, serde_json::Error> {
    let mut message = serde_json::to_value(event)?;

    if let Some(fields) = message.as_object_mut() {
        fields.insert("take".to_owned(), take.into());
    }

    let json = serde_json::to_string(&message)?;

    Ok(format!("window.__markhorShell?.dictationEvent({json})"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const TAKE: u64 = 4;

    fn call(event: &Event) -> String {
        page_call(event, TAKE).unwrap_or_default()
    }

    #[test]
    fn partial_text_reaches_the_page_as_a_json_string() {
        let said = call(&Event::Partial {
            text: "say \"hi\"\n".to_owned(),
        });

        assert_eq!(
            said,
            r#"window.__markhorShell?.dictationEvent({"kind":"partial","take":4,"text":"say \"hi\"\n"})"#
        );
    }

    #[test]
    fn a_transcript_cannot_close_the_call_and_run_script() {
        let said = call(&Event::Final {
            text: "x'); alert(1); ('".to_owned(),
        });

        assert!(said.starts_with("window.__markhorShell?.dictationEvent({\"kind\":\"final\""));
        assert_eq!(said.matches("dictationEvent(").count(), 1);
        assert!(said.ends_with("\"})"));
    }

    #[test]
    fn a_failure_names_its_reason_the_way_the_page_expects() {
        let said = call(&Event::Failed(Failure::new(
            Reason::UnsupportedLanguage,
            "No on-device German",
        )));

        assert!(said.contains(r#""kind":"failed""#));
        assert!(said.contains(r#""reason":"unsupported-language""#));
        assert!(said.contains(r#""message":"No on-device German""#));
    }

    #[test]
    fn listening_and_levels_carry_no_text() {
        assert_eq!(
            call(&Event::Listening),
            r#"window.__markhorShell?.dictationEvent({"kind":"listening","take":4})"#
        );
        assert!(call(&Event::Level { level: 0.5 }).contains(r#""level":0.5"#));
    }

    #[test]
    fn the_page_bridge_defines_what_the_shell_calls_and_invokes() {
        let bridge = include_str!("../window/page-bridge.js");
        let app = include_str!("../desktop-app.rs");
        let build = include_str!("../../build.rs");

        assert!(bridge.contains("shell.dictationEvent = "));

        for command in [
            "dictation_start",
            "dictation_stop",
            "dictation_cancel",
            "dictation_languages",
            "dictation_open_settings",
        ] {
            assert!(
                bridge.contains(&format!("\"{command}\"")),
                "bridge: {command}"
            );
            assert!(app.contains(command), "handler: {command}");
            assert!(
                build.contains(&format!("\"{command}\"")),
                "build: {command}"
            );
        }
    }

    #[test]
    fn only_a_final_result_or_a_failure_ends_the_take() {
        assert!(
            Event::Final {
                text: String::new()
            }
            .ends_take()
        );
        assert!(Event::Failed(Failure::new(Reason::Busy, "x")).ends_take());
        assert!(!Event::Listening.ends_take());
        assert!(!Event::Partial { text: "a".into() }.ends_take());
    }
}
