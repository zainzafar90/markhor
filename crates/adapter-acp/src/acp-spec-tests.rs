use super::*;

fn spec() -> AcpAgentSpec {
    AcpAgentSpec {
        id: AcpAgentId::parse("hermes").unwrap_or_else(|error| panic!("{error}")),
        label: "Hermes".to_owned(),
        command: PathBuf::from("/usr/local/bin/hermes"),
        args: vec!["acp".to_owned()],
        env_allow: vec!["HERMES_HOME".to_owned()],
    }
}

#[test]
fn a_plain_spec_passes() {
    assert!(spec().checked().is_ok());
}

#[test]
fn a_relative_command_is_refused_so_the_path_search_never_picks_the_binary() {
    let relative = AcpAgentSpec {
        command: PathBuf::from("hermes"),
        ..spec()
    };

    assert!(relative.checked().is_err());
}

#[test]
fn an_argument_with_a_nul_or_nothing_in_it_is_refused() {
    for bad in ["", "a\0b"] {
        let broken = AcpAgentSpec {
            args: vec![bad.to_owned()],
            ..spec()
        };

        assert!(broken.checked().is_err(), "{bad:?}");
    }
}

#[test]
fn env_names_that_are_not_shell_safe_or_would_spoof_markhor_are_refused() {
    for bad in [
        "",
        "lower",
        "1ABC",
        "A-B",
        "MARKHOR_ORIGIN",
        "MARKHOR_MCP_TOKEN",
        "MARKHOR_ORIGIN",
    ] {
        let broken = AcpAgentSpec {
            env_allow: vec![bad.to_owned()],
            ..spec()
        };

        assert!(broken.checked().is_err(), "{bad}");
    }
}

#[test]
fn a_label_with_a_control_character_is_refused_so_it_cannot_forge_terminal_output() {
    let broken = AcpAgentSpec {
        label: "Her\x1b[31mmes".to_owned(),
        ..spec()
    };

    assert!(broken.checked().is_err());
}
