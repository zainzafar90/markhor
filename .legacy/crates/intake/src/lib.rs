//! M1-01 durable command intake. Accepts queue-next commands into SQLite and
//! serves them over a loopback HTTP boundary. Nothing here dispatches to a
//! native harness; accepted bookkeeping is not an external effect.

pub mod http;
pub mod model;
pub mod store;
pub mod submit;

pub use model::{Accepted, Defaults, EnvironmentInfo, IntakeError, QueueView, Receipt, Snapshot};
pub use store::Store;
pub use submit::{CommandKind, Overrides, Submission};
