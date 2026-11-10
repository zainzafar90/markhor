use markhor_contract::project_script::ProjectScript;
use serde_json::Value;

use crate::scripts::rules::check_scripts;

const KNOWN_TOP: [&str; 3] = ["$schema", "scripts", "env"];
const KNOWN_SCRIPT: [&str; 3] = ["name", "command", "timeout_secs"];
const DEFAULT_TIMEOUT_SECS: u32 = 600;

pub struct Parsed {
    pub scripts: Vec<ProjectScript>,
    pub ignored: Vec<String>,
}

fn unknown(object: &serde_json::Map<String, Value>, known: &[&str], prefix: &str) -> Vec<String> {
    object
        .keys()
        .filter(|key| !known.contains(&key.as_str()))
        .map(|key| format!("{prefix}{key}"))
        .collect()
}

fn script_of(
    index: usize,
    value: &Value,
    ignored: &mut Vec<String>,
) -> Result<ProjectScript, String> {
    let object = value
        .as_object()
        .ok_or_else(|| format!("scripts[{index}] must be an object"))?;
    let text = |key: &str| {
        object
            .get(key)
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| format!("scripts[{index}].{key} must be a string"))
    };
    let timeout_secs = match object.get("timeout_secs") {
        None => DEFAULT_TIMEOUT_SECS,
        Some(value) => value
            .as_u64()
            .and_then(|secs| u32::try_from(secs).ok())
            .ok_or_else(|| format!("scripts[{index}].timeout_secs must be a whole number"))?,
    };

    ignored.extend(unknown(object, &KNOWN_SCRIPT, "scripts[]."));

    Ok(ProjectScript {
        name: text("name")?,
        command: text("command")?,
        timeout_secs,
    })
}

/* the same script rules as the stored list */
pub fn parse_project_file(text: &str) -> Result<Parsed, String> {
    let value: Value =
        serde_json::from_str(text).map_err(|error| format!("not valid JSON: {error}"))?;
    let object = value
        .as_object()
        .ok_or_else(|| "the file must hold a JSON object".to_owned())?;
    let mut ignored = unknown(object, &KNOWN_TOP, "");
    let mut scripts = Vec::new();

    match object.get("scripts") {
        None => {}
        Some(Value::Array(items)) => {
            for (index, item) in items.iter().enumerate() {
                scripts.push(script_of(index, item, &mut ignored)?);
            }
        }
        Some(_) => return Err("scripts must be a list".to_owned()),
    }

    check_scripts(&scripts).map_err(|error| error.to_string())?;
    ignored.sort();
    ignored.dedup();

    Ok(Parsed { scripts, ignored })
}

#[cfg(test)]
mod tests {
    use super::parse_project_file;

    #[test]
    fn scripts_parse_with_a_default_timeout() {
        let parsed = parse_project_file(
            r#"{"$schema":"x","scripts":[{"name":"setup","command":"npm ci"}]}"#,
        )
        .unwrap();

        assert_eq!(parsed.scripts[0].timeout_secs, 600);
        assert!(parsed.ignored.is_empty());
    }

    #[test]
    fn unknown_fields_are_listed_not_refused() {
        let parsed =
            parse_project_file(r#"{"theme":1,"scripts":[{"name":"a","command":"b","icon":"x"}]}"#)
                .unwrap();

        assert_eq!(parsed.ignored, vec!["scripts[].icon", "theme"]);
    }

    #[test]
    fn bad_files_are_refused_with_a_reason() {
        for bad in [
            "[]",
            "{",
            r#"{"scripts":{}}"#,
            r#"{"scripts":[{"name":"Bad Name","command":"x"}]}"#,
            r#"{"scripts":[{"name":"a","command":" "}]}"#,
            r#"{"scripts":[{"name":"a","command":"x","timeout_secs":-1}]}"#,
            r#"{"scripts":[1]}"#,
        ] {
            assert!(parse_project_file(bad).is_err(), "{bad}");
        }
    }
}
