//! # Effect: the declarative effects namespace
//!
//! ## Contract
//!
//! - Declares `Action`, `Execute`, `RunTime` and the process-wide `Ledger`
//!   (runtime user-visible effect ledger and double-effect detector).
//! - `MUST NOT` execute an effect without a capability: `Action::EffectActionRow` is
//!   parameterized by `TCapability` and run through `RunTime::EffectRunTime`
//!   (mechanism: type).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Effect::Action` and
//!   `Effect::RunTime` own their contracts and refusals.
//!
//! Schema index: `Effect` declares the `Effect` namespace and its children.

/// The effect value (`Struct`) and its one-shot sibling (`Once`).
pub mod Action;

/// The process-wide user-visible effect ledger and double-effect detector.
pub mod Ledger;

/// The runtime trait for providing capabilities and executing effects.
pub mod RunTime;

/// Convenience function for executing an action via the runtime.
pub mod Execute;
