use crate::maintenance::status::StatusReport;

pub fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["B", "KiB", "MiB", "GiB"];
    let mut value = bytes as f64;
    let mut unit = 0;

    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }

    match unit {
        0 => format!("{bytes} B"),
        _ => format!("{value:.1} {}", UNITS[unit]),
    }
}

fn or_dash(value: Option<String>) -> String {
    value.unwrap_or_else(|| "-".to_owned())
}

pub fn status_text(report: &StatusReport) -> String {
    let state = match report.running {
        true => "running",
        false => "not running",
    };
    let listening = match (report.running, &report.listening) {
        (_, Some(addr)) => addr.clone(),
        (true, None) => "unknown".to_owned(),
        (false, None) => "-".to_owned(),
    };
    let rows = [
        ("version", report.version.to_owned()),
        ("data folder", report.data_dir.display().to_string()),
        (
            "schema",
            or_dash(report.schema_version.map(|v| format!("v{v}"))),
        ),
        ("store size", or_dash(report.store_bytes.map(format_bytes))),
        ("chats", or_dash(report.chats.map(|n| n.to_string()))),
        (
            "active runs",
            or_dash(report.active_runs.map(|n| n.to_string())),
        ),
        ("listening", listening),
    ];
    let lines = rows.map(|(name, value)| format!("{name:<12}{value}"));

    format!("markhor is {state}\n{}", lines.join("\n"))
}
