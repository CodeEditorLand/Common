//! # Debug Service
//!
//! Defines the abstract contract for the Debugging service, which is
//! responsible for launching and communicating with Debug Adapters.
//!
//! Schema index: `Debug` declares the `Debug` namespace and its children.

/// Trait for managing debug sessions, breakpoints, and DAP messages.
pub mod Service;
