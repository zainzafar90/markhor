use std::ops::Deref;
use std::sync::Arc;

use crate::stream::stream_record::Journal;
use crate::wire::wire_transport::Transport;

#[derive(Debug, Clone, Copy)]
pub struct Cursor {
    pub journal: Journal,
    pub seq: u64,
}

pub struct Pinned {
    pub transport: Arc<Transport>,
    pub epoch: u64,
}

impl Deref for Pinned {
    type Target = Transport;

    fn deref(&self) -> &Transport {
        &self.transport
    }
}
