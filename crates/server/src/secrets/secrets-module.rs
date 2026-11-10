#[path = "secrets-error.rs"]
pub mod error;
#[path = "secrets-read.rs"]
pub mod read;
#[path = "secrets-reference.rs"]
pub mod reference;
#[cfg(test)]
#[path = "secrets-tests.rs"]
mod tests;
