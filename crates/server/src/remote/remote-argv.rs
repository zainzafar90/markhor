const CONNECT_TIMEOUT_SECS: u32 = 10;
const READY_WAIT_SECS: u32 = 15;

pub const EXIT_MISSING: i32 = 127;
pub const EXIT_NOT_READY: i32 = 4;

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

/* fixed text; only the numeric port is interpolated */
pub fn remote_script(remote_port: u16) -> String {
    format!(
        "command -v markhor >/dev/null 2>&1 || exit {EXIT_MISSING}; \
         markhor status >/dev/null 2>&1 && exit 0; \
         nohup markhor serve --bind 127.0.0.1:{remote_port} >/dev/null 2>&1 </dev/null & \
         i=0; while [ $i -lt {READY_WAIT_SECS} ]; do sleep 1; \
         markhor status >/dev/null 2>&1 && exit 0; i=$((i+1)); done; exit {EXIT_NOT_READY}"
    )
}

pub fn probe_argv(host: &str, remote_port: u16) -> Vec<String> {
    let mut args = base_args();

    args.extend(["--".to_owned(), host.to_owned(), remote_script(remote_port)]);

    args
}

pub fn tunnel_argv(host: &str, local_port: u16, remote_port: u16) -> Vec<String> {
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
        format!("127.0.0.1:{local_port}:127.0.0.1:{remote_port}"),
        "--".to_owned(),
        host.to_owned(),
    ]);

    args
}
