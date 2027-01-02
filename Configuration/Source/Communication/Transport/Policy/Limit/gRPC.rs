//! # Transport::Policy::Limit::gRPC: the gRPC carrier capacity and budget ceilings
//!
//! ## Contract
//!
//! - `Capacity`: the gRPC carrier capacity bounds.
//! - `Budget`: the gRPC carrier timeout and budget bounds.
//!
//! ## Limits
//!
//! - Constants only; carrier adapters own enforcement.

/// the gRPC carrier capacity bounds
#[path = "gRPC/Capacity.rs"]
pub mod Capacity;

/// the gRPC carrier timeout and budget bounds
#[path = "gRPC/Budget.rs"]
pub mod Budget;
