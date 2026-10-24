use serde::Deserialize;
use serde_json::Value;

#[derive(Clone, Copy, Deserialize)]
pub enum Kind {
    #[serde(rename = "fake.ack")]
    Ack,
    #[serde(rename = "fake.approval_requested")]
    ApprovalRequested,
    #[serde(rename = "fake.approval_resolved")]
    ApprovalResolved,
    #[serde(rename = "fake.side_effect_result")]
    Effect,
    #[serde(rename = "fake.completed")]
    Completed,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Event {
    #[serde(rename = "type")]
    pub kind: Kind,
    pub command_id: String,
    pub run_id: String,
    pub request_id: Option<String>,
    pub approved: Option<bool>,
    pub counter: Option<u64>,
    pub outcome: Option<String>,
}

pub fn identifier(value: &str) -> Result<(), String> {
    let number = value.parse::<u64>().map_err(|_| "invalid identifier")?;
    if number.to_string() != value {
        return Err("noncanonical identifier".into());
    }
    Ok(())
}

impl Event {
    pub fn decode(value: &Value) -> Result<Self, String> {
        let event: Self = serde_json::from_value(value.clone()).map_err(|e| e.to_string())?;
        identifier(&event.command_id)?;
        identifier(&event.run_id)?;
        if let Some(id) = &event.request_id {
            identifier(id)?;
        }
        let fields = (
            event.request_id.is_some(),
            event.approved.is_some(),
            event.counter.is_some(),
            event.outcome.is_some(),
        );
        let expected = match event.kind {
            Kind::Ack => (false, false, false, false),
            Kind::ApprovalRequested => (true, false, false, false),
            Kind::ApprovalResolved => (true, true, false, false),
            Kind::Effect => (false, false, true, false),
            Kind::Completed => (false, false, false, true),
        };
        if fields != expected {
            return Err("invalid event fields".into());
        }
        Ok(event)
    }
}
