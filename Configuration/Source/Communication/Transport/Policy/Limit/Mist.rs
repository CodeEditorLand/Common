//! # Transport::Policy::Limit::Mist: the Mist WebSocket reconnect base ladder and cap step
//!
//! ## Contract
//!
//! - `ReconnectBase`: the shared reconnect base delays in milliseconds, indexed by
//!   attempt count; Grove's five-attempt reconnect loop consumes this ladder.
//! - `ReconnectCap`: the cap reconnect delay in milliseconds; Wind appends it
//!   after the base ladder and clamps later attempts to it while its explicit
//!   30 s dead threshold runs.
//!
//! ## Limits
//!
//! - Constants only; clients own exhaustion policy and the 30 s dead threshold.
//!
//! Because: Grove and Wind duplicated the Mist reconnect ladder; one authored
//! base/cap owner keeps the shared values from drifting while each client keeps
//! its exhaustion policy explicit.

/// the shared base reconnect delays in milliseconds
#[path = "Mist/ReconnectBase.rs"]
pub mod ReconnectBase;

/// the cap reconnect delay in milliseconds
#[path = "Mist/ReconnectCap.rs"]
pub mod ReconnectCap;
