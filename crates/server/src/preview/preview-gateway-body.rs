use std::error::Error;
use std::fmt;
use std::pin::Pin;
use std::task::{Context, Poll};

use hyper::body::{Body, Bytes, Frame, Incoming, SizeHint};
use tokio::task::AbortHandle;

use crate::preview::slot::ActiveGuard;

#[derive(Debug)]
pub enum BodyError {
    TooLarge,
    Read(hyper::Error),
}

impl fmt::Display for BodyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLarge => f.write_str("the request body is over the preview limit"),
            Self::Read(error) => write!(f, "cannot read the request body: {error}"),
        }
    }
}

impl Error for BodyError {}

/* a request body that ends the request once it passes the limit */
pub struct Limited {
    inner: Incoming,
    left: u64,
}

impl Limited {
    pub fn new(inner: Incoming, limit: u64) -> Self {
        Self { inner, left: limit }
    }
}

impl Body for Limited {
    type Data = Bytes;
    type Error = BodyError;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, BodyError>>> {
        match Pin::new(&mut self.inner).poll_frame(cx) {
            Poll::Ready(Some(Ok(frame))) => {
                let size = frame.data_ref().map_or(0, |data| data.len() as u64);

                if size > self.left {
                    return Poll::Ready(Some(Err(BodyError::TooLarge)));
                }

                self.left -= size;
                Poll::Ready(Some(Ok(frame)))
            }
            Poll::Ready(Some(Err(error))) => Poll::Ready(Some(Err(BodyError::Read(error)))),
            Poll::Ready(None) => Poll::Ready(None),
            Poll::Pending => Poll::Pending,
        }
    }

    fn is_end_stream(&self) -> bool {
        self.inner.is_end_stream()
    }

    fn size_hint(&self) -> SizeHint {
        self.inner.size_hint()
    }
}

/* true when a failed send was our own limit, not the dev server */
pub fn is_limit_error(error: &hyper::Error) -> bool {
    let mut source = error.source();

    while let Some(cause) = source {
        if matches!(cause.downcast_ref::<BodyError>(), Some(BodyError::TooLarge)) {
            return true;
        }

        source = cause.source();
    }

    false
}

pub struct AbortOnDrop(Option<AbortHandle>);

impl AbortOnDrop {
    pub fn new(handle: AbortHandle) -> Self {
        Self(Some(handle))
    }

    /* an upgraded connection must outlive the reply */
    pub fn disarm(mut self) {
        self.0 = None;
    }
}

impl Drop for AbortOnDrop {
    fn drop(&mut self) {
        if let Some(handle) = self.0.take() {
            handle.abort();
        }
    }
}

/* the reply body; dropping it ends the upstream connection */
pub struct Guarded {
    inner: Incoming,
    _abort: AbortOnDrop,
    _active: ActiveGuard,
}

impl Guarded {
    pub fn new(inner: Incoming, abort: AbortOnDrop, active: ActiveGuard) -> Self {
        Self {
            inner,
            _abort: abort,
            _active: active,
        }
    }
}

impl Body for Guarded {
    type Data = Bytes;
    type Error = hyper::Error;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, hyper::Error>>> {
        Pin::new(&mut self.inner).poll_frame(cx)
    }

    fn is_end_stream(&self) -> bool {
        self.inner.is_end_stream()
    }

    fn size_hint(&self) -> SizeHint {
        self.inner.size_hint()
    }
}
