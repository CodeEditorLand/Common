//! # Transport::Manifest::Entry::Policy: channel policy structs

/// Whether a row can be cancelled, and the method that cancels it.
pub mod Cancellation;

/// A channel's backpressure policy.
pub mod Backpressure;

/// A channel's reconnect policy.
pub mod Reconnect;
