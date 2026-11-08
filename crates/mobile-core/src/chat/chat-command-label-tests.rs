/* ported from T3 Code (MIT): packages/client-runtime/src/work-log/commandLabel.test.ts */
use super::*;

fn label(command: &str) -> String {
    command_label(command)
}

#[test]
fn a_login_shell_wrapper_shows_the_command_inside() {
    assert_eq!(label(r#"/bin/bash -lc "pnpm test""#), "pnpm test");
    assert_eq!(label("/bin/zsh -lc 'git status -s'"), "git status -s");
    assert_eq!(label("bash -c ls"), "ls");
}

#[test]
fn escaped_quotes_inside_the_wrapper_are_restored() {
    assert_eq!(label(r#"/bin/bash -lc "echo \"hi\"""#), r#"echo "hi""#);
}

#[test]
fn a_plain_command_passes_through() {
    assert_eq!(label("pnpm test"), "pnpm test");
    assert_eq!(label("bashful --help"), "bashful --help");
    assert_eq!(label("sh"), "sh");
}

#[test]
fn shell_options_before_c_are_skipped() {
    assert_eq!(
        label("/bin/bash --rcfile /tmp/config -c 'git status'"),
        "git status"
    );
    assert_eq!(
        label(r#""C:\Program Files\Git\bin\bash.exe" -lc "git status""#),
        "git status"
    );
}

#[test]
fn a_shell_that_runs_a_script_file_is_not_unwrapped() {
    assert_eq!(
        label("zsh script.sh -c 'git status'"),
        "zsh script.sh -c 'git status'"
    );
    assert_eq!(label("zsh -lc 'git status"), "zsh -lc 'git status");
    assert_eq!(label("zsh -lc"), "zsh -lc");
}

#[test]
fn env_and_sudo_wrappers_with_their_options_are_removed() {
    assert_eq!(
        label("zsh -lc 'CI=1 env -u DEBUG sudo -u root vp test run'"),
        "vp test run"
    );
    assert_eq!(label("sudo -u root pnpm test"), "pnpm test");
    assert_eq!(label("PATH+=:/tools npm test"), "npm test");
}

#[test]
fn a_command_that_is_only_a_wrapper_keeps_its_text() {
    assert_eq!(label("zsh -lc 'env'"), "env");
    assert_eq!(label("sudo"), "sudo");
}

#[test]
fn leading_cd_and_setup_commands_are_dropped() {
    assert_eq!(
        label("cd packages/client-runtime && vp test run"),
        "vp test run"
    );
    assert_eq!(
        label("cd $(find . -type d | head -1) && git status"),
        "git status"
    );
    assert_eq!(
        label("cd /tmp && # use the workspace\nnpm test"),
        "npm test"
    );
    assert_eq!(
        label("cd ${ROOT:-path;with;semicolons} && bun test"),
        "bun test"
    );
    assert_eq!(label("source ~/.nvm/nvm.sh && nvm use"), "nvm use");
    assert_eq!(label("unset DEBUG; node app.js"), "node app.js");
    assert_eq!(
        label("/bin/zsh -lc 'cd app && pnpm build && pnpm test'"),
        "pnpm build && pnpm test"
    );
}

#[test]
fn a_command_with_only_setup_keeps_its_text_and_case_matters() {
    assert_eq!(label("export NODE_ENV=test"), "export NODE_ENV=test");
    assert_eq!(label("cd /tmp"), "cd /tmp");
    assert_eq!(label("CD /tmp && npm test"), "CD /tmp && npm test");
}

#[test]
fn powershell_wrappers_show_their_script() {
    assert_eq!(
        label(r#"powershell.exe -NoProfile -Command "Get-Date""#),
        "Get-Date"
    );
    assert_eq!(label("pwsh -NoLogo -c git status"), "git status");
    assert_eq!(
        label(r#"powershell -NoProfile -Command "Set-Location C:\repo; npm test""#),
        "npm test"
    );
    assert_eq!(
        label("powershell -File run.ps1"),
        "powershell -File run.ps1"
    );
}

#[test]
fn leading_comments_are_skipped() {
    assert_eq!(label("# first\n  # second\ngit status"), "git status");
}

#[test]
fn nested_shells_stop_at_a_bounded_depth() {
    let mut command = "git status".to_owned();

    for _ in 0..9 {
        command = format!("sh -c '{}'", command.replace('\'', "'\\''"));
    }

    assert!(label(&command).starts_with("sh -c"));
}

#[test]
fn a_long_run_of_setup_segments_is_bounded() {
    let mut parts: Vec<String> = (0..2000).map(|at| format!("export V{at}=1")).collect();

    parts.push("npm test".to_owned());

    assert!(label(&parts.join(";")).starts_with("export V"));
}

#[test]
fn a_redacted_command_with_intact_quoting_unwraps() {
    let input =
        r#"/bin/zsh -lc 'curl -H "Authorization: Bearer [REDACTED_SECRET]" https://example.com'"#;

    assert_eq!(
        label(input),
        r#"curl -H "Authorization: Bearer [REDACTED_SECRET]" https://example.com"#
    );
}

#[test]
fn a_wrapper_broken_by_redaction_keeps_its_text() {
    let input = r#"/bin/zsh -lc "python3 -c 'token=[REDACTED_SECRET]"apiToken\"]; print(token)'""#;

    assert_eq!(label(input), input);
}

#[test]
fn control_characters_show_as_pictures() {
    assert_eq!(
        label("printf '\u{1b}[31mred\u{1b}[0m'"),
        "printf '\u{241b}[31mred\u{241b}[0m'"
    );
    assert_eq!(
        label("printf 'a\\tb'\r\necho done"),
        "printf 'a\\tb'\r\necho done"
    );
}
