use serde::{Deserialize, Serialize};

use crate::ids::EnvironmentId;
use crate::pull_request_conversation::PrSide;
use crate::pull_request_facts::PrPart;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrVerdict {
    Comment,
    Approve,
    RequestChanges,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PrLineComment {
    pub path: String,
    pub line: u32,
    pub start_line: Option<u32>,
    pub side: PrSide,
    pub body: String,
}

/* bodies go on stdin; never retried */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum PrWrite {
    Comment {
        body: String,
    },
    Reply {
        thread_id: String,
        body: String,
    },
    Resolve {
        thread_id: String,
        resolved: bool,
    },
    /* one host call, pinned to head */
    Review {
        verdict: PrVerdict,
        summary: Option<String>,
        comments: Vec<PrLineComment>,
    },
    /* false converts back to draft */
    Ready {
        ready: bool,
    },
    /* null leaves a field as it is */
    Edit {
        title: Option<String>,
        body: Option<String>,
    },
    /* failed jobs only */
    Rerun {},
    /* false closes; true reopens */
    Open {
        open: bool,
    },
}

/* a moved head is pr_head_moved */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PrWriteRequest {
    pub number: u64,
    pub head: String,
    pub write: PrWrite,
    /* the saved draft revision this send is made of; only it is dropped */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub draft_revision: Option<u64>,
}

/* head: the host's head after the write */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrWriteReply {
    pub environment_id: EnvironmentId,
    pub number: u64,
    pub head: String,
    pub changed: Vec<PrPart>,
}
