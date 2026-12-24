//! # Transport::Error::With: chainable setters

/// Sets one context entry.
pub mod WithContext;

/// Sets the correlation/request id.
pub mod WithCorrelationIdentifier;

/// Sets the invoked method.
pub mod WithMethod;

/// Sets the retry attempt count.
pub mod WithRetryAttempt;

/// Sets the boxed cause.
pub mod WithSource;

/// Sets the transport kind.
pub mod WithTransportKind;
