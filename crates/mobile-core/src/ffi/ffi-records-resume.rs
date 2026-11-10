#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ResumeArmed {
    pub task_id: String,
    pub resumes_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ResumeState {
    pub auto_resume: bool,
    pub offered: bool,
    pub resets_at: Option<String>,
    pub armed: Option<ResumeArmed>,
}
