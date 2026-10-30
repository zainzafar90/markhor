use std::collections::HashSet;

use markhor_contract::project_script::ProjectScript;

use crate::op_error::OpError;

pub const MAX_SCRIPTS: usize = 20;
pub const MAX_NAME_LEN: usize = 32;
pub const MAX_COMMAND_BYTES: usize = 16 * 1024;
pub const MAX_TIMEOUT_SECS: u32 = 24 * 60 * 60;

/* lowercase slug: safe in menus and the palette */
fn valid_name(name: &str) -> bool {
    let allowed = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';

    !name.is_empty()
        && name.len() <= MAX_NAME_LEN
        && !name.starts_with('-')
        && name.chars().all(allowed)
}

fn check_script(script: &ProjectScript) -> Result<(), OpError> {
    if !valid_name(&script.name) {
        return Err(OpError::invalid(format!(
            "script names are 1 to {MAX_NAME_LEN} of a-z 0-9 -, not starting with -"
        )));
    }

    if script.command.trim().is_empty() {
        return Err(OpError::invalid(format!(
            "script {} has no command",
            script.name
        )));
    }

    if script.command.len() > MAX_COMMAND_BYTES || script.command.contains('\0') {
        return Err(OpError::invalid(format!(
            "script {} must be at most {MAX_COMMAND_BYTES} bytes with no NUL",
            script.name
        )));
    }

    if !(1..=MAX_TIMEOUT_SECS).contains(&script.timeout_secs) {
        return Err(OpError::invalid(format!(
            "script {} needs a timeout of 1 to {MAX_TIMEOUT_SECS} seconds",
            script.name
        )));
    }

    Ok(())
}

/* the whole list, as stored */
pub fn check_scripts(scripts: &[ProjectScript]) -> Result<(), OpError> {
    if scripts.len() > MAX_SCRIPTS {
        return Err(OpError::invalid(format!(
            "a project has at most {MAX_SCRIPTS} scripts"
        )));
    }

    let mut names = HashSet::new();

    for script in scripts {
        check_script(script)?;

        if !names.insert(script.name.as_str()) {
            return Err(OpError::invalid(format!(
                "two scripts are named {}",
                script.name
            )));
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn script(name: &str, command: &str, timeout_secs: u32) -> ProjectScript {
        ProjectScript {
            name: name.to_owned(),
            command: command.to_owned(),
            timeout_secs,
        }
    }

    #[test]
    fn slug_names_with_commands_and_timeouts_are_kept() {
        let scripts = [
            script("setup", "pnpm i", 600),
            script("test-all", "cargo t", 1),
        ];

        assert!(check_scripts(&scripts).is_ok());
    }

    #[test]
    fn names_outside_the_slug_rule_are_refused_so_menus_stay_terse() {
        for name in ["", "Dev", "-x", "run tests", &"a".repeat(MAX_NAME_LEN + 1)] {
            assert!(check_scripts(&[script(name, "true", 5)]).is_err(), "{name}");
        }
    }

    #[test]
    fn blank_commands_zero_timeouts_and_duplicates_are_refused() {
        assert!(check_scripts(&[script("dev", "  ", 5)]).is_err());
        assert!(check_scripts(&[script("dev", "true", 0)]).is_err());
        assert!(check_scripts(&[script("dev", "a\0b", 5)]).is_err());
        assert!(check_scripts(&[script("dev", "a", 5), script("dev", "b", 5)]).is_err());
    }

    #[test]
    fn more_than_the_cap_is_refused_rather_than_cut() {
        let many: Vec<_> = (0..=MAX_SCRIPTS)
            .map(|at| script(&format!("s{at}"), "true", 5))
            .collect();

        assert!(check_scripts(&many).is_err());
    }
}
