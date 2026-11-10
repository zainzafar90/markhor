use axum::http::Method;
use markhor_contract::ids::EnvironmentId;

use crate::access::rate_limit::Admission;
use crate::http::error::ApiError;
use crate::peer::client::PeerClient;
use crate::peer::route::{Forward, PUBLISH_DEADLINE};
use crate::peer::store::Peer;

/* polling reads must not starve sends and interrupts */
fn is_read(method: &Method) -> bool {
    matches!(*method, Method::GET | Method::HEAD | Method::OPTIONS)
}

/* one bucket per peer, call type and read or write */
fn limit_key(peer_id: &str, rule: Forward, method: &Method) -> String {
    let kind = match rule {
        Forward::Stream(_) => "stream",
        Forward::Call(deadline) if deadline == PUBLISH_DEADLINE => "publish",
        Forward::Call(_) if is_read(method) => "call",
        Forward::Call(_) => "call-write",
    };

    format!("{peer_id}:{kind}")
}

pub fn refuse_if_limited(
    client: &PeerClient,
    env: EnvironmentId,
    peer: &Peer,
    rule: Forward,
    method: &Method,
) -> Result<(), ApiError> {
    let Admission::Limited { retry_after_secs } =
        client.admit(&limit_key(&peer.name, rule, method))
    else {
        return Ok(());
    };

    tracing::warn!(peer = %peer.name, retry_after_secs, "limited calls to a peer");

    Err(ApiError::rate_limited(
        env,
        format!(
            "too many calls to {}; nothing was sent, retry after {retry_after_secs} s",
            peer.name
        ),
        retry_after_secs,
    ))
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn each_call_type_has_its_own_bucket() {
        let call = Forward::Call(Duration::from_secs(90));
        let stream = Forward::Stream(Duration::from_secs(10));
        let publish = Forward::Call(PUBLISH_DEADLINE);
        let client = PeerClient::new();

        for _ in 0..120 {
            assert_eq!(
                client.admit(&limit_key("mac", call, &Method::GET)),
                Admission::Allowed
            );
        }

        assert!(matches!(
            client.admit(&limit_key("mac", call, &Method::GET)),
            Admission::Limited { .. }
        ));
        assert_eq!(
            client.admit(&limit_key("mac", stream, &Method::GET)),
            Admission::Allowed
        );
        assert_eq!(
            client.admit(&limit_key("mac", publish, &Method::GET)),
            Admission::Allowed
        );
        assert_eq!(
            client.admit(&limit_key("box", call, &Method::GET)),
            Admission::Allowed
        );
        assert_eq!(
            client.admit(&limit_key("mac", call, &Method::POST)),
            Admission::Allowed
        );
    }
}
