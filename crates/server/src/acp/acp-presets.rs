/* suggestion only; Markhor never runs it unasked */
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Preset {
    pub label: &'static str,
    pub command: &'static str,
    pub args: &'static [&'static str],
    /* shown with the suggestion when flag is unconfirmed */
    pub note: Option<&'static str>,
}

/* antigravity installs managed, not from a command line */
pub const PRESET_IDS: [&str; 5] = ["hermes", "gemini", "grok", "devin", "antigravity"];

pub fn preset(id: &str) -> Option<Preset> {
    match id {
        "hermes" => Some(Preset {
            label: "Hermes",
            command: "hermes",
            args: &["acp"],
            note: None,
        }),
        "gemini" => Some(Preset {
            label: "Gemini CLI",
            command: "gemini",
            args: &["--acp"],
            note: Some("flag from the ACP registry, unverified here; check `gemini --help`"),
        }),
        "grok" => Some(Preset {
            label: "Grok",
            command: "grok",
            args: &["--no-auto-update", "agent", "--no-leader", "stdio"],
            note: None,
        }),
        "devin" => Some(Preset {
            label: "Devin",
            command: "devin",
            args: &["acp"],
            note: None,
        }),
        _ => None,
    }
}

impl Preset {
    pub fn line(&self) -> String {
        let mut words = vec![self.command];

        words.extend(self.args);

        words.join(" ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_listed_id_has_a_preset_and_other_ids_have_none() {
        for id in PRESET_IDS.iter().filter(|id| **id != "antigravity") {
            assert!(preset(id).is_some(), "{id}");
        }

        assert!(preset("antigravity").is_none());
        assert!(preset("cursor").is_none());
    }

    #[test]
    fn the_unverified_gemini_flag_carries_a_note_and_the_others_do_not() {
        assert!(preset("gemini").unwrap().note.is_some());
        assert!(preset("hermes").unwrap().note.is_none());
        assert_eq!(preset("hermes").unwrap().line(), "hermes acp");
    }

    #[test]
    fn gemini_starts_with_the_registry_flag() {
        assert_eq!(preset("gemini").unwrap().line(), "gemini --acp");
    }
}
