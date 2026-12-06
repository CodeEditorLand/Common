//! # Effect Module
//!
//! Defines the core components of the declarative, effects-based architecture:
//! the action struct, the runtime trait for executing effects, and a
//! convenience helper.
//!
//! Schema index: `Effect` declares the `Effect` namespace and its children.

/// The core action struct - a first-class async operation value.
pub mod Action;

/// The runtime trait for providing capabilities and executing effects.
pub mod RunTime;

/// Convenience function for executing an action via the runtime.
pub mod Execute;
