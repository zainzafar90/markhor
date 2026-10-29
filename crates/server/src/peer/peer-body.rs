use axum::body::Body;
use hyper::body::{Body as HttpBody, Frame};
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};
use tokio::time::Instant;

struct DeadlineBody {
    body: Body,
    deadline: Pin<Box<tokio::time::Sleep>>,
    ended: bool,
}

impl HttpBody for DeadlineBody {
    type Data = axum::body::Bytes;
    type Error = std::io::Error;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Self::Data>, Self::Error>>> {
        if self.ended {
            return Poll::Ready(None);
        }

        if self.deadline.as_mut().poll(cx).is_ready() {
            self.ended = true;
            self.body = Body::empty();

            return Poll::Ready(Some(Err(std::io::Error::new(
                std::io::ErrorKind::TimedOut,
                "peer body deadline elapsed",
            ))));
        }

        let frame = Pin::new(&mut self.body).poll_frame(cx);

        if frame.is_ready() && matches!(&frame, Poll::Ready(None | Some(Err(_)))) {
            self.ended = true;
        }

        frame.map(|frame| frame.map(|frame| frame.map_err(std::io::Error::other)))
    }
}

pub fn bounded(body: Body, deadline: Instant) -> Body {
    Body::new(DeadlineBody {
        body,
        deadline: Box::pin(tokio::time::sleep_until(deadline)),
        ended: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_body_that_never_finishes_cannot_outlive_the_call_deadline() {
        let body = Body::from_stream(futures::stream::pending::<Result<String, std::io::Error>>());
        let body = bounded(body, Instant::now());
        let read = axum::body::to_bytes(body, 1024);
        let result = tokio::time::timeout(std::time::Duration::from_millis(100), read).await;

        assert!(
            matches!(result, Ok(Err(_))),
            "body was not cut off by its deadline"
        );
    }
}
