use std::sync::Arc;
use std::time::Duration;

use axum::Json;
use axum::body::Body;
use axum::extract::State;
use axum::http::{Request, StatusCode, header};
use zenro_contract::peer::{PeerInfo, PeerList, PeerStatus};
use zenro_contract::reply::{EnvironmentInfo, ErrorCode};

use crate::http::error::ApiError;
use crate::peer::client::PeerClient;
use crate::peer::store::{Peer, load_peers};
use crate::server_app::App;

const PROBE_DEADLINE: Duration = Duration::from_secs(3);
const PROBE_BODY_LIMIT: usize = 64 * 1024;

/* probes every peer at once; tokens never leave */
pub async fn get_peers(State(app): State<Arc<App>>) -> Result<Json<PeerList>, ApiError> {
    let env = app.environment_id();
    let peers = load_peers(&app.data_dir).map_err(|error| {
        tracing::error!(%error, "cannot read peers");
        ApiError::new(Some(env), ErrorCode::PersistenceFailed, "cannot read peers")
    })?;
    let probes = peers.iter().map(|peer| probe(&app.peer_client, peer));
    let peers = futures::future::join_all(probes).await;

    Ok(Json(PeerList {
        environment_id: env,
        peers,
    }))
}

async fn probe(client: &PeerClient, peer: &Peer) -> PeerInfo {
    let (status, peer_environment_id) = match environment_of(client, peer).await {
        Ok(info) => (PeerStatus::Online, Some(info.environment_id)),
        Err(status) => (status, None),
    };

    PeerInfo {
        peer_id: peer.name.clone(),
        status,
        peer_environment_id,
    }
}

async fn environment_of(client: &PeerClient, peer: &Peer) -> Result<EnvironmentInfo, PeerStatus> {
    let request = Request::get(format!("{}/v1/environment", peer.url))
        .header(header::AUTHORIZATION, format!("Bearer {}", peer.token))
        .body(Body::empty())
        .map_err(|_| PeerStatus::Offline)?;
    let reply = client
        .send(request, PROBE_DEADLINE)
        .await
        .map_err(|_| PeerStatus::Offline)?;

    match reply.status() {
        StatusCode::OK => {}
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => return Err(PeerStatus::Rejected),
        _ => return Err(PeerStatus::Offline),
    }

    let read = axum::body::to_bytes(Body::new(reply.into_body()), PROBE_BODY_LIMIT);
    let bytes = tokio::time::timeout(PROBE_DEADLINE, read)
        .await
        .map_err(|_| PeerStatus::Offline)?
        .map_err(|_| PeerStatus::Offline)?;

    serde_json::from_slice(&bytes).map_err(|error| {
        tracing::warn!(peer = %peer.name, %error, "peer environment reply is invalid");
        PeerStatus::Offline
    })
}
