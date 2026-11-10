use serde::Serialize;

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Pass,
    Warn,
    Fail,
}

/* message and fix never hold secrets */
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Check {
    pub name: String,
    pub level: Level,
    pub message: String,
    pub fix: Option<String>,
}

impl Check {
    pub fn pass(name: &str, message: impl Into<String>) -> Self {
        Self::new(name, Level::Pass, message, None)
    }

    pub fn warn(name: &str, message: impl Into<String>, fix: impl Into<String>) -> Self {
        Self::new(name, Level::Warn, message, Some(fix.into()))
    }

    pub fn fail(name: &str, message: impl Into<String>, fix: impl Into<String>) -> Self {
        Self::new(name, Level::Fail, message, Some(fix.into()))
    }

    pub fn at(
        level: Level,
        name: &str,
        message: impl Into<String>,
        fix: impl Into<String>,
    ) -> Self {
        Self::new(name, level, message, Some(fix.into()))
    }

    fn new(name: &str, level: Level, message: impl Into<String>, fix: Option<String>) -> Self {
        Self {
            name: name.to_owned(),
            level,
            message: message.into(),
            fix,
        }
    }
}

/* 1 any fail, 2 warnings only */
pub fn exit_code(checks: &[Check]) -> u8 {
    match checks.iter().map(|check| check.level).max() {
        Some(Level::Fail) => 1,
        Some(Level::Warn) => 2,
        _ => 0,
    }
}

pub fn doctor_text(checks: &[Check]) -> String {
    let width = checks.iter().map(|c| c.name.len()).max().unwrap_or(0);
    let mut lines = Vec::new();

    for check in checks {
        let tag = match check.level {
            Level::Pass => "pass",
            Level::Warn => "warn",
            Level::Fail => "fail",
        };

        lines.push(format!("[{tag}] {:<width$}  {}", check.name, check.message));

        if let Some(fix) = &check.fix {
            lines.push(format!("       {:<width$}  fix: {fix}", ""));
        }
    }

    lines.join("\n")
}

/* text for stdout, code for exit */
pub struct CodedOutcome {
    pub text: String,
    pub code: u8,
}
