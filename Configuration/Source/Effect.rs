//! # Effect Module
//!
//! ## What this is
//!
//! The module interface for the declarative effects architecture: the
//! `Action` struct, the `RunTime` trait that executes effects, and the
//! `Execute` helper; it declares the `Effect` namespace and its children.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `Effect::Action` and
//!   `Effect::RunTime` own their contracts and refusals.
//! Schema index: `Effect` declares the `Effect` namespace and its children.

/// The core action struct - a first-class async operation value.
pub mod Action;

/// The runtime trait for providing capabilities and executing effects.
pub mod RunTime;

/// Convenience function for executing an action via the runtime.
pub mod Execute;
