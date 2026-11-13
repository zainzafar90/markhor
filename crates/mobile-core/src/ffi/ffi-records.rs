#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum ChangeScope {
    Inbox,
    Connection,
    Usage,
    Clone,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum ConnectionState {
    Connecting,
    Connected,
    Reconnecting,
    Offline,
    Suspended,
    Unpaired,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum AgentKind {
    Claude,
    Codex,
    Opencode,
    Pi,
    Cursor,
    Acp,
    Fake,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum AskKind {
    Approval,
    Question,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct PairPreview {
    pub origin: String,
    pub host: String,
    pub carries_credential: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ServerSummary {
    pub id: String,
    pub name: String,
    pub host: String,
    pub connection: ConnectionState,
}

/* names a saved server that moved address */
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct PairOutcome {
    pub server_id: String,
    pub replaced: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ClientConfig {
    pub user_agent: String,
    pub cache_dir: String,
    pub allow_loopback_http: bool,
}
