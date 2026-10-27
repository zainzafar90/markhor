use std::error::Error;
use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

use hyper::body::{Body, Bytes, Frame, Incoming, SizeHint};

use crate::preview::session_end::SessionEnd;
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

pub fn is_limit_error(error: &(dyn Error + 'static)) -> bool {
    let mut source = Some(error);

    while let Some(cause) = source {
        if matches!(cause.downcast_ref::<BodyError>(), Some(BodyError::TooLarge)) {
            return true;
        }

        source = cause.source();
    }

    false
}

#[derive(Debug)]
pub enum GuardError {
    Upstream(hyper::Error),
    SessionEnded,
}

impl fmt::Display for GuardError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Upstream(error) => write!(f, "the dev server's reply failed: {error}"),
            Self::SessionEnded => f.write_str("the preview session ended"),
        }
    }
}

impl Error for GuardError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Upstream(error) => Some(error),
            Self::SessionEnded => None,
        }
    }
}

/* a streamed reply stops when its session is revoked or expires */
pub struct Guarded {
    inner: Incoming,
    ended: Pin<Box<dyn Future<Output = ()> + Send>>,
    cut: bool,
    _active: ActiveGuard,
}

impl Guarded {
    pub fn new(inner: Incoming, active: ActiveGuard, session: SessionEnd) -> Self {
        Self {
            inner,
            ended: Box::pin(session.ended()),
            cut: false,
            _active: active,
        }
    }
}

impl Body for Guarded {
    type Data = Bytes;
    type Error = GuardError;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, GuardError>>> {
        if !self.cut && self.ended.as_mut().poll(cx).is_ready() {
            self.cut = true;
        }

        if self.cut {
            return Poll::Ready(Some(Err(GuardError::SessionEnded)));
        }

        match Pin::new(&mut self.inner).poll_frame(cx) {
            Poll::Ready(Some(Ok(frame))) => Poll::Ready(Some(Ok(frame))),
            Poll::Ready(Some(Err(error))) => Poll::Ready(Some(Err(GuardError::Upstream(error)))),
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
