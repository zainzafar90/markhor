use std::io;
use std::net::SocketAddr;
use std::sync::Mutex;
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

/* below node's five second idle timeout */
const POOL_IDLE: Duration = Duration::from_secs(4);
const POOL_PER_HOST: usize = 8;

#[derive(Debug)]
pub enum UpstreamError {
    Connect(io::Error),
    TimedOut,
    /* the process on the port is not the approved one */
    Lost,
    Unreadable,
    Request(hyper::Error),
    BadTarget,
}

struct Kept {
    sender: SendRequest<Limited>,
    since: Instant,
}

/* a connection is verified once, when it opens; requests on it reach that process */
pub struct UpstreamPool {
    connect: Duration,
    kept: Mutex<Vec<Kept>>,
}

impl UpstreamPool {
    pub fn new(connect: Duration) -> Self {
        Self {
            connect,
            kept: Mutex::new(Vec::new()),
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

        match check.verify(upstream).await {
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

    /* a busy or closed connection is never handed out */
    fn take(&self) -> Option<SendRequest<Limited>> {
        let mut kept = lock(&self.kept);

        kept.retain(|each| {
            !each.sender.is_closed()
                && !(each.sender.is_ready() && each.since.elapsed() > POOL_IDLE)
        });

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
    }
}

/* the request line carries no authority */
fn origin_form(uri: &Uri) -> Option<Uri> {
    let mut parts = Parts::default();

    parts.path_and_query = Some(uri.path_and_query()?.clone());

    Uri::from_parts(parts).ok()
}
