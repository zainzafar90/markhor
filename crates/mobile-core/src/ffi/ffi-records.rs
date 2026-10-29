#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum ChangeScope {
    Inbox,
    Connection,
    Usage,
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
    Acp,
    Fake,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum AskKind {
    Approval,
    Question,
}

/* what the server shows for the pairing link */
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct PairPreview {
    pub origin: String,
    pub host: String,
    pub carries_credential: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ClientConfig {
    /* Zenro/<version> (iPhone; iOS 18) */
    pub user_agent: String,
    /* the platform cache folder; snapshots live here */
    pub cache_dir: String,
    /* debug builds only: http on 127.0.0.1 and localhost */
    pub allow_loopback_http: bool,
}
