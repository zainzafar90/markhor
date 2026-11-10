/* a waiting auto-resume for the chat's last limit failure */
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ResumeArmed {
    pub task_id: String,
    pub resumes_at: String,
}

/* offer is set only after a usage-limit failure with a known reset */
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ResumeState {
    pub auto_resume: bool,
    pub offered: bool,
    pub resets_at: Option<String>,
    pub armed: Option<ResumeArmed>,
}
