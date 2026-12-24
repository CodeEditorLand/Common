//! # Transport::Error::Failure::Transport: transport-level failure constructors

/// Builds an `InvalidRequest` error.
pub mod InvalidRequest;

/// Builds a `NotFound` error.
pub mod NotFound;

/// Builds a `NotSupported` error.
pub mod NotSupported;

/// Builds a `RateLimited` error.
pub mod RateLimited;

/// Builds a `RemoteError` error.
pub mod Remote;

/// Builds a `Timeout` error.
pub mod Timeout;
