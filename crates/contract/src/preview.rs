use serde::{Deserialize, Serialize};

use crate::ids::{ConversationId, EnvironmentId};

pub const MAX_SLOTS: usize = 10;
pub const TICKET_SECS: u64 = 60;

/* off means the gateway is not running at all */
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GatewayState {
    Ready,
    PublicBind,
}

/* a dev server this chat started, found on a loopback port */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PreviewServer {
    pub port: u16,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreviewServers {
    pub environment_id: EnvironmentId,
    pub gateway: GatewayState,
    pub servers: Vec<PreviewServer>,
}

/* confirmed is true only when a person typed a port Zenro did not start */
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpenPreview {
    pub port: u16,
    pub confirmed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SlotState {
    Running,
    Stopped,
}

/* gateway_port is the slot's own origin; upstream_port is on the host's loopback */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PreviewSlot {
    pub slot: u8,
    pub conversation_id: ConversationId,
    pub upstream_port: u16,
    pub gateway_port: u16,
    pub label: String,
    pub state: SlotState,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreviewSlotReply {
    pub environment_id: EnvironmentId,
    pub replayed: bool,
    pub slot: PreviewSlot,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreviewSlots {
    pub environment_id: EnvironmentId,
    pub slots: Vec<PreviewSlot>,
}

/* path is where the gateway lands after sign-in; it must start with one slash */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PreviewTicketRequest {
    pub path: String,
}

/* enter_path is relative to the slot's origin and works once */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreviewTicket {
    pub environment_id: EnvironmentId,
    pub gateway_port: u16,
    pub enter_path: String,
    pub expires_in_secs: u64,
}
