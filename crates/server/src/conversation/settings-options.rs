use markhor_contract::agent_options::AgentOptions;
use markhor_contract::ids::ConversationId;
use rusqlite::{Connection, params};

use crate::op_error::OpError;

/* None picks keep the current value */
pub fn merged_options(current: AgentOptions, picked: AgentOptions) -> AgentOptions {
    AgentOptions {
        fast_mode: picked.fast_mode.or(current.fast_mode),
        thinking: picked.thinking.or(current.thinking),
    }
}

/* only an option changed by both sides conflicts */
pub fn options_conflict(then: AgentOptions, current: AgentOptions, next: AgentOptions) -> bool {
    let both = |here: bool, there: bool| here && there;

    both(
        next.fast_mode != current.fast_mode,
        then.fast_mode != current.fast_mode,
    ) || both(
        next.thinking != current.thinking,
        then.thinking != current.thinking,
    )
}

/* NULL column: every option at its default */
pub fn options_column(options: AgentOptions) -> Result<Option<String>, OpError> {
    if options.is_default() {
        return Ok(None);
    }

    serde_json::to_string(&options)
        .map(Some)
        .map_err(|error| OpError::Persistence(format!("agent options do not encode: {error}")))
}

/* rebuild writes what the journal says */
pub fn save_options(
    conn: &Connection,
    id: ConversationId,
    options: AgentOptions,
) -> Result<(), OpError> {
    conn.execute(
        "UPDATE conversations SET agent_options = ?2 WHERE conversation_id = ?1",
        params![id.to_string(), options_column(options)?],
    )?;

    Ok(())
}

pub fn parse_options(stored: Option<&str>) -> Result<AgentOptions, OpError> {
    let Some(text) = stored else {
        return Ok(AgentOptions::default());
    };

    serde_json::from_str(text)
        .map_err(|error| OpError::Persistence(format!("stored agent options {text}: {error}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    const FAST: AgentOptions = AgentOptions {
        fast_mode: Some(true),
        thinking: None,
    };

    #[test]
    fn a_pick_changes_only_its_own_option() {
        let picked = AgentOptions {
            fast_mode: None,
            thinking: Some(false),
        };
        let merged = merged_options(FAST, picked);

        assert_eq!(merged.fast_mode, Some(true));
        assert_eq!(merged.thinking, Some(false));
    }

    #[test]
    fn stale_changes_conflict_only_on_the_same_option() {
        let then = AgentOptions::default();
        let thinking_off = AgentOptions {
            thinking: Some(false),
            ..FAST
        };

        assert!(!options_conflict(then, FAST, thinking_off));
        assert!(options_conflict(then, FAST, AgentOptions::default()));
    }

    #[test]
    fn defaults_store_as_null_and_set_options_round_trip() {
        assert_eq!(options_column(AgentOptions::default()).unwrap(), None);

        let text = options_column(FAST).unwrap();

        assert_eq!(parse_options(text.as_deref()).unwrap(), FAST);
        assert_eq!(parse_options(None).unwrap(), AgentOptions::default());
        assert!(parse_options(Some("{\"turbo\":1}")).is_err());
    }
}
