use std::net::SocketAddr;
use std::sync::{Mutex, MutexGuard};

use tokio::net::TcpListener;

/* close-on-exec lands after socket(); forks leak it */
static GATE: Mutex<()> = Mutex::new(());

/* held across spawn so no child forks mid-bind */
pub fn spawning() -> MutexGuard<'static, ()> {
    GATE.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/* bind never overlaps a spawn */
pub fn bind(addr: SocketAddr) -> std::io::Result<TcpListener> {
    let std_listener = {
        let _gate = spawning();

        std::net::TcpListener::bind(addr)?
    };

    std_listener.set_nonblocking(true)?;
    TcpListener::from_std(std_listener)
}
