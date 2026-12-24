//! # Transport::Error::Construct: error construction

/// Builds an error with no source, method, correlation id, transport kind,
/// retry count or context.
pub mod New;

/// Builds a `ConnectionFailed` error.
pub mod Connection;

/// Builds an `InternalError` error.
pub mod Internal;
