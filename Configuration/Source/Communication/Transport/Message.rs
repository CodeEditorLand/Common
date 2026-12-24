//! # Transport::Message: transport error, request, response, config, context and type values

/// The transport error type.
pub mod Error;

/// The transport request type.
pub mod Request;

/// The transport response type.
pub mod Response;

/// Transport configuration and its builders.
pub mod Config;

/// One selection's inputs.
pub mod Context;

/// Which mechanism carries the message, and how it is detected.
pub mod Type;
