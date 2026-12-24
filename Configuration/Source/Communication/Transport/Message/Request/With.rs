//! # Transport::Request::With: chainable request setters

/// Sets the correlation identifier.
pub mod WithCorrelationIdentifier;

/// Sets one metadata entry.
pub mod WithMetadata;

/// Replaces the metadata map.
pub mod WithMetadataMap;

/// Sets the binary payload.
pub mod WithPayload;

/// Sets the `priority` metadata key.
pub mod WithPriority;

/// Sets the `timeout_ms` metadata key.
pub mod WithTimeout;

/// Sets the preferred transport hint.
pub mod WithTransportHint;
