#[path = "find-count.rs"]
pub mod count;
#[cfg(test)]
#[path = "find-hidden-corpus.rs"]
mod corpus;
#[path = "find-hidden.rs"]
pub mod hidden;
#[path = "find-hidden-marks.rs"]
pub mod hidden_marks;
#[path = "find-hidden-store.rs"]
pub mod hidden_store;
#[path = "find-prefetch.rs"]
pub mod prefetch;
#[path = "find-query.rs"]
pub mod query;
#[path = "find-read.rs"]
pub mod read;
#[path = "find-reference.rs"]
pub mod reference;
#[path = "find-text.rs"]
pub mod text;
#[path = "find-visible.rs"]
pub mod visible;
#[path = "find-vocab.rs"]
pub mod vocab;
