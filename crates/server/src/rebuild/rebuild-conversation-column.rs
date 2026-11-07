use crate::store::schema_controls::NATIVE_MODE;

/* only these assignments ever reach the UPDATE */
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConversationColumn {
    NextPosition,
    QueuePausedReason,
    QueuePausedCleared,
    ResumeSession,
    Subagents,
    DefaultModel,
    PermissionMode,
    Plan,
    Effort,
    NativeControls,
}

impl ConversationColumn {
    /* the value, when present, is bound as ?2 */
    pub fn assignment(self) -> String {
        match self {
            Self::NextPosition => "next_queue_position = next_queue_position + 1".to_owned(),
            Self::QueuePausedReason => "queue_paused_reason = ?2".to_owned(),
            Self::QueuePausedCleared => "queue_paused_reason = NULL".to_owned(),
            Self::ResumeSession => "resume_session_id = ?2".to_owned(),
            Self::Subagents => "subagents = ?2".to_owned(),
            Self::DefaultModel => "default_model = ?2".to_owned(),
            Self::PermissionMode => "permission_mode = ?2".to_owned(),
            Self::Plan => "plan = ?2".to_owned(),
            Self::Effort => "effort = ?2".to_owned(),
            Self::NativeControls => {
                format!("permission_mode = {NATIVE_MODE}, plan = 'off', effort = 'default'")
            }
        }
    }
}
