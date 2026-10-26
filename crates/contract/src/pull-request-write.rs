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

/* a pending comment on a line of the diff the user read */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PrLineComment {
    pub path: String,
    pub line: u32,
    pub start_line: Option<u32>,
    pub side: PrSide,
    pub body: String,
}

/* bodies go to gh on stdin; no write is ever retried by the server */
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
    /* one host call, pinned to the request's head */
    Review {
        verdict: PrVerdict,
        summary: Option<String>,
        comments: Vec<PrLineComment>,
    },
    /* false converts back to a draft */
    Ready {
        ready: bool,
    },
    /* a null field is left as it is */
    Edit {
        title: Option<String>,
        body: Option<String>,
    },
    /* failed jobs of the GitHub Actions runs behind the failing checks */
    Rerun {},
    /* false closes, true reopens */
    Open {
        open: bool,
    },
}

/* number and head are the ones the user read; a moved head is pr_head_moved */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PrWriteRequest {
    pub number: u64,
    pub head: String,
    pub write: PrWrite,
}

/* head is the host's head after the write; changed is what was re-read */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrWriteReply {
    pub environment_id: EnvironmentId,
    pub number: u64,
    pub head: String,
    pub changed: Vec<PrPart>,
}
