//! # Transport::Response::Check: response validation

/// Refuses an empty correlation id, a success carrying an error, and a failure
/// carrying no error.
pub mod Validate;
