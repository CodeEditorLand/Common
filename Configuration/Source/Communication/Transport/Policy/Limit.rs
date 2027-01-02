//! # Transport::Policy::Limit: the authored frame, capacity, budget and timeout numbers
//!
//! ## Contract
//!
//! - `Frame`: the gRPC frame layout and length-prefixed header sizes.
//! - `gRPC`: the `Capacity` and `Budget` ceilings of the gRPC carrier.
//! - `Tauri`: the Tauri IPC outbound queue and renderer coalescer bounds.
//! - `Mist`: the Mist WebSocket reconnect base ladder and cap step.
//! - Values are consumed by `Validate::Table::Fn`, the generated projections
//!   and the carrier adapters.
//!
//! ## Limits
//!
//! - Constants only; carrier adapters own enforcement.

/// the gRPC frame layout and length-prefixed header sizes
#[path = "Limit/Frame.rs"]
pub mod Frame;

/// the gRPC carrier capacity and budget ceilings
#[path = "Limit/gRPC.rs"]
pub mod gRPC;

/// the Tauri IPC queue and coalescer bounds
#[path = "Limit/Tauri.rs"]
pub mod Tauri;

/// the Mist WebSocket reconnect base ladder and cap step
#[path = "Limit/Mist.rs"]
pub mod Mist;
