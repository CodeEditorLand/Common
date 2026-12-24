//! # Transport::Config::WithTransport: transport-list and per-transport configuration builders

/// Adds a forbidden transport type.
pub mod AddForbiddenTransport;

/// Sets the allowed transport types for auto-selection.
pub mod WithAllowedTransports;

/// Sets the forbidden transport types.
pub mod WithForbiddenTransport;

/// Sets a transport-specific configuration override.
pub mod WithTransportConfiguration;
