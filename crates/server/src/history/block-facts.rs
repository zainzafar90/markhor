use markhor_contract::tool_facts::ToolFacts;

use crate::op_error::OpError;

/* default facts store as NULL, like old rows */
pub fn facts_column(facts: &ToolFacts) -> Result<Option<String>, OpError> {
    if facts.is_default() {
        return Ok(None);
    }

    Ok(Some(serde_json::to_string(facts)?))
}
