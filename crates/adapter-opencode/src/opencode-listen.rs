use std::time::Duration;

use tokio::io::{AsyncBufReadExt, BufReader, Lines};
use tokio::process::ChildStdout;
use tokio::time::timeout;

const LISTENING: &str = "server listening on http://127.0.0.1:";

/* never a guessed port: no bind race */
pub async fn listening_port(
    stdout: ChildStdout,
    limit: Duration,
    password: String,
) -> Result<u16, String> {
    let mut lines = BufReader::new(stdout).lines();
    let found = timeout(limit, first_port(&mut lines, &password))
        .await
        .map_err(|_| format!("opencode serve did not report its port within {limit:?}"))??;

    tokio::spawn(drain(lines, password));

    Ok(found)
}

async fn first_port(
    lines: &mut Lines<BufReader<ChildStdout>>,
    password: &str,
) -> Result<u16, String> {
    loop {
        match lines.next_line().await {
            Ok(Some(line)) => match parse_port(&line) {
                Some(port) => return Ok(port),
                None => log_line(&line, password),
            },
            Ok(None) => return Err("opencode serve exited before listening".to_owned()),
            Err(error) => return Err(format!("could not read opencode stdout: {error}")),
        }
    }
}

pub fn parse_port(line: &str) -> Option<u16> {
    let rest = &line[line.find(LISTENING)? + LISTENING.len()..];
    let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();

    digits.parse().ok().filter(|port| *port != 0)
}

async fn drain(mut lines: Lines<BufReader<ChildStdout>>, password: String) {
    while let Ok(Some(line)) = lines.next_line().await {
        log_line(&line, &password);
    }
}

fn log_line(line: &str, password: &str) {
    tracing::debug!(line = %line.replace(password, "[redacted]"), "opencode stdout");
}

#[cfg(test)]
mod tests {
    use super::parse_port;

    #[test]
    fn reads_only_a_loopback_listening_line() {
        assert_eq!(
            parse_port("server listening on http://127.0.0.1:56462"),
            Some(56462)
        );
        assert_eq!(parse_port("server listening on http://0.0.0.0:56462"), None);
        assert_eq!(parse_port("server listening on http://127.0.0.1:0"), None);
        assert_eq!(
            parse_port("server listening on http://127.0.0.1:99999"),
            None
        );
        assert_eq!(parse_port("starting"), None);
    }
}
