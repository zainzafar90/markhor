use markhor_contract::folder_files::{FileEdit, FileSource, FileText, FolderFiles};
use markhor_contract::ids::EnvironmentId;

const MAIN: &str = "fn main() {\n    println!(\"hello, world\");\n}\n";

pub fn demo_files(environment_id: EnvironmentId) -> FolderFiles {
    FolderFiles {
        environment_id,
        root: "/demo".to_owned(),
        root_id: None,
        source: FileSource::Git,
        files: ["Cargo.toml", "README.md", "src/lib.rs", "src/main.rs"]
            .map(str::to_owned)
            .to_vec(),
        links: Vec::new(),
        changed: Vec::new(),
        truncated: false,
    }
}

/* None: no such file in the demo */
pub fn demo_file(environment_id: EnvironmentId, path: &str) -> Option<FileText> {
    demo_files(environment_id)
        .files
        .contains(&path.to_owned())
        .then(|| FileText {
            environment_id,
            root_id: None,
            path: path.to_owned(),
            size: MAIN.len() as u64,
            text: MAIN.to_owned(),
            truncated: false,
            exact: None,
            edit: FileEdit::Editable,
            last_writer: None,
        })
}
