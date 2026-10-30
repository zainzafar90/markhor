use markhor_contract::agent_version::{AgentVersion, upgrade_message};
use serde_json::Value;

use crate::wire::text_at;

/* the v2 app-server wire Markhor speaks */
pub const MIN_CODEX: AgentVersion = AgentVersion::new(0, 146, 0);
pub const UPGRADE: &str = "npm install -g @openai/codex@latest";

/* userAgent is "<originator>/<version> (...)" */
pub fn outdated(initialize: &Value) -> Option<String> {
    let agent = text_at(initialize, "/userAgent");
    let (_, version) = agent.split_once('/')?;

    upgrade_message("Codex", version, MIN_CODEX, UPGRADE)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::outdated;

    #[test]
    fn only_a_known_old_user_agent_is_refused() {
        let old = json!({ "userAgent": "codex_cli_rs/0.120.3 (Mac OS 15.0; arm64) zed" });
        let new = json!({ "userAgent": "codex_cli_rs/0.164.0 (Linux; x86_64)" });

        assert!(outdated(&old).is_some_and(|error| error.contains("0.120.3")));
        assert_eq!(outdated(&new), None);
        assert_eq!(outdated(&json!({})), None, "unknown: proceed");
    }
}
