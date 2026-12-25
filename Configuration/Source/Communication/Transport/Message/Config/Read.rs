//! # Transport::Config::Read: effective timeout, retry delay and transport allowance reads

/// Gets the effective retry delay for a given attempt number, considering
/// jitter.
pub mod EffectiveRetryDelay;

/// Gets the effective timeout for a request.
pub mod EffectiveTimeout;

/// Gets the transport-specific configuration override for a transport kind.
pub mod GetTransportConfiguration;

/// Checks if a transport type is allowed by this configuration.
pub mod IsAllowed;
