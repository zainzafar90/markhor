use crate::ffi::ffi_records_step::{StepImages, ToolLine, ToolStatus};
use crate::rich::rich_build::*;
use crate::rich::rich_model::{ColumnAlign, ListItem, RichBlock};

const INSTALL: &str = "cargo build --release -p markhor-server && cp target/release/markhor-server ~/.local/bin/markhor-server";

const SNIPPET: &str = "fn toggle(theme: Theme) -> Theme {\n    match theme {\n        Theme::Light => Theme::Dark,\n        Theme::Dark => Theme::Light,\n    }\n}";

fn nested() -> RichBlock {
    let inner = RichBlock::List {
        ordered: false,
        start: None,
        items: vec![item(vec![text("persist it in `settings.json`")])],
    };

    RichBlock::List {
        ordered: true,
        start: Some(1),
        items: vec![
            item(vec![text("Add the toggle row"), inner]),
            item(vec![text("Read the value on launch")]),
            ListItem {
                checked: Some(true),
                blocks: vec![text("Cover it with a test")],
            },
        ],
    }
}

fn table() -> RichBlock {
    RichBlock::Table {
        aligns: vec![ColumnAlign::Start, ColumnAlign::End],
        header: vec![cell("File"), cell("Lines")],
        rows: vec![
            vec![cell("settings.rs"), cell("+24")],
            vec![cell("theme.rs"), cell("+11")],
        ],
    }
}

pub fn showcase() -> Vec<RichBlock> {
    vec![
        heading(2, "Dark mode toggle"),
        para(vec![
            plain("I added a "),
            bold("toggle"),
            plain(" to "),
            code("Settings"),
            plain(" and wired it to "),
            italic("the stored theme"),
            plain(". Notes are in "),
            link("the docs", "https://markhor.test/docs/theme"),
            plain("."),
        ]),
        nested(),
        para(vec![
            plain("Run "),
            code("cargo test"),
            plain(" then "),
            code("pnpm check"),
            plain(", and see "),
            code("crates/mobile-core/src/session/session-background-state.rs"),
            plain(" for the rest."),
        ]),
        fence("rust", SNIPPET),
        fence("bash", INSTALL),
        RichBlock::Quote {
            blocks: vec![text("The toggle follows the system until you set it.")],
        },
        table(),
        RichBlock::Rule,
        text("Say the word and I will cover the Android side too."),
    ]
}

pub fn tools() -> Vec<ToolLine> {
    let line = |key: &str, name: &str, summary: &str, status| ToolLine {
        key: key.to_owned(),
        name: name.to_owned(),
        summary: summary.to_owned(),
        status,
        has_output: true,
        images: StepImages::default(),
        edits: Vec::new(),
    };

    vec![
        line("demo-tool-1", "Read", "settings.rs", ToolStatus::Done),
        line(
            "demo-tool-2",
            "Grep",
            "\"theme\" in crates/",
            ToolStatus::Done,
        ),
        line("demo-tool-3", "Edit", "settings.rs", ToolStatus::Done),
        line(
            "demo-tool-4",
            "Bash",
            "cargo test -p markhor-ui",
            ToolStatus::Failed,
        ),
    ]
}
