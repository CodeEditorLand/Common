//! # Transport::Policy::Limit::gRPC::Budget: the gRPC carrier timeout and budget bounds
//!
//! ## Contract
//!
//! - One leaf per authored timeout or queue-wait budget consumed by the gRPC
//!   carrier adapters.
//!
//! ## Limits
//!
//! - Constants only; no runtime behavior.

/// default gRPC request timeout in milliseconds
#[path = "Budget/DefaultRequestTimeoutMilliseconds.rs"]
pub mod DefaultRequestTimeoutMilliseconds;

/// total gRPC connect budget in milliseconds
#[path = "Budget/ConnectBudgetMilliseconds.rs"]
pub mod ConnectBudgetMilliseconds;

/// gRPC accepted-connection slot wait in milliseconds
#[path = "Budget/ConnectionTimeoutMilliseconds.rs"]
pub mod ConnectionTimeoutMilliseconds;

/// how long a gRPC cancellation frame may wait for queue capacity
#[path = "Budget/CancelBudgetMilliseconds.rs"]
pub mod CancelBudgetMilliseconds;

/// how long a gRPC notification may wait for queue capacity
#[path = "Budget/NotifyBudgetMilliseconds.rs"]
pub mod NotifyBudgetMilliseconds;
