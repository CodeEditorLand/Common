//! # Transport::Policy::Limit::gRPC::Capacity: the gRPC carrier capacity bounds
//!
//! ## Contract
//!
//! - One leaf per authored capacity bound consumed by the gRPC carrier
//!   adapters.
//!
//! ## Limits
//!
//! - Constants only; no runtime behavior.

/// gRPC outbound sink capacity per multiplexer
#[path = "Capacity/SinkCapacity.rs"]
pub mod SinkCapacity;

/// gRPC concurrent connection ceiling
#[path = "Capacity/MaxConnections.rs"]
pub mod MaxConnections;

/// gRPC concurrent pending request ceiling
#[path = "Capacity/MaxPendingRequests.rs"]
pub mod MaxPendingRequests;

/// gRPC concurrent reverse-RPC task ceiling
#[path = "Capacity/MaxReverseTasks.rs"]
pub mod MaxReverseTasks;

/// largest encoded gRPC message in bytes (4 MiB)
#[path = "Capacity/MaxMessageBytes.rs"]
pub mod MaxMessageBytes;

/// bounded gRPC notification coalescer queue capacity
#[path = "Capacity/NotificationQueueCapacity.rs"]
pub mod NotificationQueueCapacity;
