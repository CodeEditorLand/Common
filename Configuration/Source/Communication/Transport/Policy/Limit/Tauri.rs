//! # Transport::Policy::Limit::Tauri: the Tauri IPC queue and coalescer bounds
//!
//! ## Contract
//!
//! - `OutboundQueueCapacity` bounds the Tauri IPC outbound queue while the
//!   connection is down; the `Coalesce*` leaves bound the renderer coalescer.
//!
//! ## Limits
//!
//! - Constants only; no runtime behavior.

/// Tauri IPC outbound queue capacity while the connection is down
#[path = "Tauri/OutboundQueueCapacity.rs"]
pub mod OutboundQueueCapacity;

/// Tauri renderer coalescer pending envelope capacity
#[path = "Tauri/CoalesceCapacity.rs"]
pub mod CoalesceCapacity;

/// Tauri renderer coalescer flush window in milliseconds
#[path = "Tauri/CoalesceWindowMilliseconds.rs"]
pub mod CoalesceWindowMilliseconds;

/// Tauri renderer coalescer maximum envelopes per flush pass
#[path = "Tauri/CoalesceMaxItems.rs"]
pub mod CoalesceMaxItems;

/// Tauri renderer coalescer maximum estimated payload bytes per flush pass
#[path = "Tauri/CoalesceMaxBytes.rs"]
pub mod CoalesceMaxBytes;
