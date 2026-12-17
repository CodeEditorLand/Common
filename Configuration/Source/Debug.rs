//! # Debug Service
//!
//! ## What this is
//!
//! The module interface for the Debugging service contract, which owns
//! launching and communicating with Debug Adapters; it declares the `Debug`
//! namespace and its `Service` child.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `Debug::Service` owns
//!   the debug session contract and its refusals.
//! Schema index: `Debug` declares the `Debug` namespace and its children.

/// Trait for managing debug sessions, breakpoints, and DAP messages.
pub mod Service;
