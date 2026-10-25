use std::net::SocketAddr;
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

const SAMPLE_EVERY: Duration = Duration::from_millis(20);

/* GET; returns the status, the body and the time */
pub async fn get(addr: SocketAddr, token: &str, path: &str) -> Result<(u16, String, f64), String> {
    let raw = format!(
        "GET {path} HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\nAuthorization: Bearer {token}\r\n\r\n"
    );
    let started = Instant::now();
    let mut stream = TcpStream::connect(addr)
        .await
        .map_err(|error| format!("connect {addr}: {error}"))?;

    stream
        .write_all(raw.as_bytes())
        .await
        .map_err(|error| format!("write request: {error}"))?;

    let mut bytes = Vec::new();

    stream
        .read_to_end(&mut bytes)
        .await
        .map_err(|error| format!("read reply: {error}"))?;

    let elapsed = started.elapsed().as_secs_f64() * 1000.0;
    let text = String::from_utf8(bytes).map_err(|error| format!("not UTF-8: {error}"))?;
    let status = text
        .split(' ')
        .nth(1)
        .and_then(|code| code.parse().ok())
        .ok_or_else(|| format!("GET {path}: no status line"))?;
    let body = text.split_once("\r\n\r\n").map_or("", |(_, body)| body);

    Ok((status, body.to_owned(), elapsed))
}

fn rss_kib(pid: u32) -> Option<u64> {
    let output = Command::new("ps")
        .args(["-o", "rss=", "-p", &pid.to_string()])
        .output()
        .ok()?;

    String::from_utf8_lossy(&output.stdout).trim().parse().ok()
}

/* samples this process's RSS like the S3 sampler */
pub struct RssSampler {
    stop: Arc<AtomicBool>,
    peak: Arc<AtomicU64>,
    thread: Option<JoinHandle<()>>,
    pub before_kib: u64,
}

impl RssSampler {
    pub fn start() -> Self {
        let pid = std::process::id();
        let before_kib = rss_kib(pid).unwrap_or(0);
        let stop = Arc::new(AtomicBool::new(false));
        let peak = Arc::new(AtomicU64::new(before_kib));
        let (stopping, peaking) = (stop.clone(), peak.clone());
        let thread = std::thread::spawn(move || {
            while !stopping.load(Ordering::Relaxed) {
                if let Some(rss) = rss_kib(pid) {
                    peaking.fetch_max(rss, Ordering::Relaxed);
                }

                std::thread::sleep(SAMPLE_EVERY);
            }
        });

        Self {
            stop,
            peak,
            thread: Some(thread),
            before_kib,
        }
    }

    pub fn finish(mut self) -> u64 {
        self.stop.store(true, Ordering::Relaxed);

        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }

        self.peak.load(Ordering::Relaxed)
    }
}
