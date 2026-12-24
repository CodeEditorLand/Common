//! # Transport::Request::Check: request validation

/// Refuses an empty method, empty correlation id, malformed timeout/priority
/// and malformed metadata.
pub mod Validate;
