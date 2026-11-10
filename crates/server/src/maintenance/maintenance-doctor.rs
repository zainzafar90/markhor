use std::path::PathBuf;

use clap::Args;
use serde::Serialize;

use crate::maintenance::doctor_check::{Check, CodedOutcome, doctor_text, exit_code};
use crate::maintenance::doctor_data::data_checks;
use crate::maintenance::doctor_tools::{Probe, VERSION_DEADLINE, tool_checks};
use crate::serve_cli::resolve_data_dir;

#[derive(Debug, Args)]
pub struct DoctorArgs {
    #[arg(long)]
    pub data_dir: Option<PathBuf>,
    #[arg(long, help = "Print one JSON object")]
    pub json: bool,
}

#[derive(Serialize)]
struct DoctorJson<'a> {
    code: u8,
    checks: &'a [Check],
}

pub fn run_doctor(args: DoctorArgs) -> Result<CodedOutcome, String> {
    let dir = resolve_data_dir(args.data_dir)?;
    let probe = Probe {
        path: std::env::var_os("PATH"),
        deadline: VERSION_DEADLINE,
    };
    let mut checks = data_checks(&dir);

    checks.extend(tool_checks(&probe));

    let code = exit_code(&checks);
    let text = match args.json {
        true => serde_json::to_string_pretty(&DoctorJson {
            code,
            checks: &checks,
        })
        .map_err(|error| format!("cannot encode the report: {error}"))?,
        false => doctor_text(&checks),
    };

    Ok(CodedOutcome { text, code })
}
