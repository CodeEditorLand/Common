//! # Transport::Policy::Limit::Mist::ReconnectCap: the Mist reconnect cap delay in milliseconds

/// Cap reconnect delay in milliseconds, appended after the base ladder and clamped to by Wind.
pub const Const: u64 = 5_000;
