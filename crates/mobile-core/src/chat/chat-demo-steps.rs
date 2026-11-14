use crate::ffi::ffi_records_chat::{RowBody, ToolLine, ToolStatus};

fn line(key: &str, name: &str, summary: &str) -> ToolLine {
    ToolLine {
        key: key.to_owned(),
        name: name.to_owned(),
        summary: summary.to_owned(),
        status: ToolStatus::Done,
        has_output: false,
    }
}

/* a run the agent started on its own */
pub fn parked(n: usize) -> (String, RowBody) {
    (
        format!("grp:wake:{n}"),
        RowBody::ToolGroup {
            title: "Ran 2 commands, read 2 files, used a tool".to_owned(),
            tools: vec![
                line("demo-tool-p1", "Bash", "cat /tmp/tasks/build.output"),
                line("demo-tool-p2", "Read", "/tmp/showcase/desktop-00.png"),
                line("demo-tool-p3", "Read", "/tmp/showcase/desktop-01.png"),
                line("demo-tool-p4", "Bash", "npx tsx /tmp/gate-try/run.mts"),
                line("demo-tool-p5", "Task", ""),
            ],
            running: false,
        },
    )
}

pub fn calm(n: usize) -> (String, RowBody) {
    (
        format!("t-calm{n}"),
        RowBody::ToolGroup {
            title: "Ran 2 commands, read 3 files".to_owned(),
            tools: vec![
                line("demo-tool-c1", "Bash", "git status"),
                line("demo-tool-c2", "Read", "settings.rs"),
            ],
            running: false,
        },
    )
}
