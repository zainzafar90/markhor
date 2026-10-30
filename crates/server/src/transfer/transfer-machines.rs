use markhor_contract::transfer::Machine;

use crate::import::source::host_name;
use crate::op_error::OpError;
use crate::peer::store::find_peer;
use crate::server_app::App;
use crate::transfer::endpoint::Endpoint;
use crate::transfer::hub_store::Transfer;

pub struct Machines<'a> {
    pub source: Endpoint<'a>,
    pub target: Endpoint<'a>,
}

pub fn machines<'a>(app: &'a App, transfer: &Transfer) -> Result<Machines<'a>, OpError> {
    Ok(Machines {
        source: endpoint_of(app, &transfer.source)?,
        target: endpoint_of(app, &transfer.target)?,
    })
}

pub fn endpoint_of<'a>(app: &'a App, machine: &Machine) -> Result<Endpoint<'a>, OpError> {
    match machine {
        Machine::Local => Ok(Endpoint::Local {
            app,
            name: host_name(),
        }),
        Machine::Peer { peer_id } => {
            let peer = find_peer(&app.data_dir, peer_id)
                .map_err(|error| OpError::Persistence(format!("cannot read peers: {error}")))?
                .ok_or_else(|| OpError::not_found(format!("no peer named {peer_id}")))?;

            Ok(Endpoint::Peer { app, peer })
        }
    }
}
