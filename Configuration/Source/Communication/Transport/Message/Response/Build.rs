//! # Transport::Response::Build: response construction

/// Builds a successful reply.
pub mod Success;

/// Builds a failed reply.
pub mod Failure;

/// Builds a failure carrying a transport error's code and message only.
pub mod FromTransportError;
