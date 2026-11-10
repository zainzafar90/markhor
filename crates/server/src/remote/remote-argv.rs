use std::net::SocketAddr;

const CONNECT_TIMEOUT_SECS: u32 = 10;
const READY_WAIT_SECS: u32 = 15;

const ENV_FILE: &str = "$HOME/.config/markhor/markhor.env";

pub const EXIT_MISSING: i32 = 127;
pub const EXIT_NOT_READY: i32 = 4;
pub const EXIT_NOT_INSTALLED: i32 = 5;

fn base_args() -> Vec<String> {
    [
        "-o",
        "BatchMode=yes",
        "-o",
        "StrictHostKeyChecking=ask",
        "-o",
    ]
    .iter()
    .map(|arg| (*arg).to_owned())
    .chain([format!("ConnectTimeout={CONNECT_TIMEOUT_SECS}")])
    .collect()
}

/* fixed text; prints status json once running */
pub fn remote_script() -> String {
    format!(
        "command -v markhor >/dev/null 2>&1 || exit {EXIT_MISSING}; \
         out=$(markhor status --json 2>/dev/null) && {{ printf '%s\\n' \"$out\"; exit 0; }}; \
         [ -f \"{ENV_FILE}\" ] || exit {EXIT_NOT_INSTALLED}; \
         markhor service start >/dev/null 2>&1; \
         i=0; while [ $i -lt {READY_WAIT_SECS} ]; do sleep 1; \
         out=$(markhor status --json 2>/dev/null) && {{ printf '%s\\n' \"$out\"; exit 0; }}; \
         i=$((i+1)); done; exit {EXIT_NOT_READY}"
    )
}

pub fn probe_argv(host: &str) -> Vec<String> {
    let mut args = base_args();

    args.extend(["--".to_owned(), host.to_owned(), remote_script()]);

    args
}

pub fn tunnel_argv(host: &str, local_port: u16, target: SocketAddr) -> Vec<String> {
    let mut args = base_args();

    args.extend(
        [
            "-N",
            "-T",
            "-o",
            "ExitOnForwardFailure=yes",
            "-o",
            "ServerAliveInterval=15",
            "-o",
            "ServerAliveCountMax=3",
            "-L",
        ]
        .map(str::to_owned),
    );
    args.extend([
        format!("127.0.0.1:{local_port}:{target}"),
        "--".to_owned(),
        host.to_owned(),
    ]);

    args
}
