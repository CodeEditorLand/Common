//! # Transport::Policy::Limit::Mist::ReconnectBase: the shared Mist reconnect base ladder in milliseconds

/// Reconnect base delays in milliseconds, indexed by attempt count.
pub const Const: [u64; 5] = [100, 200, 400, 1_000, 2_000];
