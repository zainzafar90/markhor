use std::io;
use std::net::SocketAddr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use hyper::body::Incoming;
use hyper::client::conn::http1::{self, SendRequest};
use hyper::http::uri::Parts;
use hyper::{Request, Response, Uri};
use hyper_util::rt::TokioIo;
use tokio::net::TcpStream;

use crate::preview::gateway_body::Limited;
use crate::preview::listener_check::{ListenerCheck, Verdict};
use crate::sync::poison_lock::lock;

const POOL_PER_HOST: usize = 8;

#[derive(Debug)]
pub enum UpstreamError {
    Connect(io::Error),
    TimedOut,
    /* port's process is not the approved one */
    Lost,
    Unreadable,
    Request(hyper::Error),
    BadTarget,
}

struct Kept {
    sender: SendRequest<Limited>,
    since: Instant,
}

/* verified once on open; requests reach that process */
pub struct UpstreamPool {
    connect: Duration,
    /* below node's five second idle timeout */
    idle: Duration,
    kept: Arc<Mutex<Vec<Kept>>>,
    reaping: Arc<AtomicBool>,
}

impl UpstreamPool {
    pub fn new(connect: Duration, idle: Duration) -> Self {
        Self {
            connect,
            idle,
            kept: Arc::default(),
            reaping: Arc::default(),
        }
    }

    pub async fn request(
        &self,
        upstream: SocketAddr,
        check: &ListenerCheck,
        mut request: Request<Limited>,
    ) -> Result<Response<Incoming>, UpstreamError> {
        *request.uri_mut() = origin_form(request.uri()).ok_or(UpstreamError::BadTarget)?;

        if let Some(mut sender) = self.take() {
            match sender.try_send_request(request).await {
                Ok(response) => {
                    self.keep(sender);

                    return Ok(response);
                }
                /* the idle connection had closed: nothing was sent */
                Err(mut failed) => match failed.take_message() {
                    Some(unsent) => request = unsent,
                    None => return Err(UpstreamError::Request(failed.into_error())),
                },
            }
        }

        let mut sender = self.open(upstream, check).await?;
        let response = sender
            .send_request(request)
            .await
            .map_err(UpstreamError::Request)?;

        self.keep(sender);

        Ok(response)
    }

    async fn open(
        &self,
        upstream: SocketAddr,
        check: &ListenerCheck,
    ) -> Result<SendRequest<Limited>, UpstreamError> {
        let stream = tokio::time::timeout(self.connect, TcpStream::connect(upstream))
            .await
            .map_err(|_| UpstreamError::TimedOut)?
            .map_err(UpstreamError::Connect)?;

        if let Err(error) = stream.set_nodelay(true) {
            tracing::debug!(%error, "cannot set TCP_NODELAY on the upstream");
        }

        let ours = stream.local_addr().map_err(UpstreamError::Connect)?;

        match check.verify(upstream, ours).await {
            Verdict::Holds => {}
            Verdict::Lost => return Err(UpstreamError::Lost),
            Verdict::Unreadable => return Err(UpstreamError::Unreadable),
        }

        let (sender, connection) = http1::handshake(TokioIo::new(stream))
            .await
            .map_err(UpstreamError::Request)?;

        tokio::spawn(async move {
            if let Err(error) = connection.with_upgrades().await {
                tracing::debug!(%error, "preview upstream connection ended");
            }
        });

        Ok(sender)
    }

    /* busy or closed connections are never handed out */
    fn take(&self) -> Option<SendRequest<Limited>> {
        let mut kept = lock(&self.kept);

        prune(&mut kept, self.idle);

        let index = kept.iter().position(|each| each.sender.is_ready())?;

        Some(kept.remove(index).sender)
    }

    fn keep(&self, sender: SendRequest<Limited>) {
        let mut kept = lock(&self.kept);

        kept.push(Kept {
            sender,
            since: Instant::now(),
        });

        if kept.len() > POOL_PER_HOST {
            kept.remove(0);
        }

        drop(kept);
        self.reap_later();
    }

    /* idle sockets close on time, not next request */
    fn reap_later(&self) {
        if self.reaping.swap(true, Ordering::AcqRel) {
            return;
        }

        let (kept, reaping, idle) = (self.kept.clone(), self.reaping.clone(), self.idle);

        tokio::spawn(async move {
            loop {
                tokio::time::sleep(idle).await;

                let mut held = lock(&kept);

                prune(&mut held, idle);

                if held.is_empty() {
                    reaping.store(false, Ordering::Release);

                    return;
                }
            }
        });
    }
}

/* busy stays; closed or long-unused connections go */
fn prune(kept: &mut Vec<Kept>, idle: Duration) {
    kept.retain(|each| {
        !each.sender.is_closed() && !(each.sender.is_ready() && each.since.elapsed() > idle)
    });
}

/* the request line carries no authority */
fn origin_form(uri: &Uri) -> Option<Uri> {
    let mut parts = Parts::default();

    parts.path_and_query = Some(uri.path_and_query()?.clone());

    Uri::from_parts(parts).ok()
}
