#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum FileCardKind {
    Image,
    File,
}

/* path is relative to the chat folder */
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct FileCardFile {
    pub path: String,
    pub name: String,
    pub size: u64,
    pub kind: FileCardKind,
}

/* command_id is the same one the web derives */
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ClosingReply {
    pub text: String,
    pub command_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ClosingBox {
    pub block_id: String,
    pub recap: String,
    pub question: Option<String>,
    pub replies: Vec<ClosingReply>,
}
