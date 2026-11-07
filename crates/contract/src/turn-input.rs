use std::path::PathBuf;

use base64ct::{Base64, Encoding};

use crate::ids::CommandId;
use crate::question::AnswerItem;

/* text into the running turn; answered by SteerDelivered */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SteerInput {
    pub command_id: CommandId,
    pub text: String,
}

/* server-stored bytes; mime is sniffed, one of IMAGE_MIMES */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TurnImage {
    pub path: PathBuf,
    pub mime: String,
    pub name: String,
}

/* skipped: decline it the agent's own way */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuestionAnswer {
    pub native_id: String,
    pub answers: Vec<AnswerItem>,
    pub skipped: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApprovalAnswer {
    Allow,
    AllowSession,
    Deny,
}

impl ApprovalAnswer {
    pub fn allows(self) -> bool {
        !matches!(self, Self::Deny)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApprovalDecision {
    pub native_id: String,
    pub answer: ApprovalAnswer,
}

pub const IMAGE_MIMES: [&str; 4] = ["image/png", "image/jpeg", "image/gif", "image/webp"];

impl TurnImage {
    /* padded standard base64 of the stored bytes */
    pub fn base64(&self) -> std::io::Result<String> {
        let bytes = std::fs::read(&self.path)?;

        Ok(Base64::encode_string(&bytes))
    }

    pub fn data_url(&self) -> std::io::Result<String> {
        Ok(format!("data:{};base64,{}", self.mime, self.base64()?))
    }

    pub fn size(&self) -> std::io::Result<u64> {
        Ok(std::fs::metadata(&self.path)?.len())
    }

    /* for agents that only open files */
    pub fn path_note(&self) -> String {
        format!(
            "[Attached image \"{}\" is saved at: {}]",
            self.name,
            self.path.display()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_and_data_url_encode_the_stored_bytes_exactly() {
        let dir = std::env::temp_dir().join(format!("markhor-turn-image-{}", std::process::id()));
        let image = TurnImage {
            path: dir.clone(),
            mime: "image/png".to_owned(),
            name: "a.png".to_owned(),
        };

        std::fs::write(&dir, b"\x89PNG").unwrap_or_else(|error| panic!("{error}"));

        assert_eq!(image.base64().ok().as_deref(), Some("iVBORw=="));
        assert_eq!(
            image.data_url().ok().as_deref(),
            Some("data:image/png;base64,iVBORw==")
        );
        assert!(image.path_note().contains("a.png"));

        std::fs::remove_file(&dir).unwrap_or_else(|error| panic!("{error}"));
    }
}
