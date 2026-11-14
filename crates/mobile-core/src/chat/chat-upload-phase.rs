/* where one image is on its way to the server */
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum UploadPhase {
    Uploading { sent: u64, total: u64 },
    Ready,
    Failed { reason: String },
}

impl UploadPhase {
    /* none when the size is unknown: show a spinner */
    pub fn fraction(&self) -> Option<f32> {
        match self {
            Self::Uploading { sent, total } if *total > 0 => {
                Some((*sent as f32 / *total as f32).clamp(0.0, 1.0))
            }
            Self::Uploading { .. } | Self::Failed { .. } => None,
            Self::Ready => Some(1.0),
        }
    }

    pub fn settled(&self) -> bool {
        matches!(self, Self::Ready)
    }
}

/* a progress report never moves the bar back */
pub fn advanced(now: &UploadPhase, sent: u64, total: u64) -> UploadPhase {
    match now {
        UploadPhase::Uploading { sent: before, .. } => UploadPhase::Uploading {
            sent: sent.max(*before).min(total),
            total,
        },
        _ => UploadPhase::Uploading {
            sent: sent.min(total),
            total,
        },
    }
}

#[cfg(test)]
#[path = "chat-upload-phase-tests.rs"]
mod tests;
