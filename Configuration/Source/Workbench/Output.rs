//! # Output: the output-channel service interface
//!
//! ## Contract
//!
//! - Schema index: declares the `Output` namespace and its `Append`, `Clear`,
//!   `Close`, `Dispose`, `Manager`, `Register`, `Replace` and `Reveal` children
//!   only.
//! - `MUST NOT` define items here; `Output::Manager` owns the channel contract
//!   and its refusals, and each constructor module owns its effect.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Output::Manager` owns the
//!   channel contract and its refusals.

/// Effect constructor for appending text to an output channel.
pub mod Append;

/// Effect constructor for clearing an output channel.
pub mod Clear;

/// Effect constructor for closing an output channel's view.
pub mod Close;

/// Effect constructor for disposing an output channel.
pub mod Dispose;

/// Trait for managing output channels.
pub mod Manager;

/// Effect constructor for registering a new output channel.
pub mod Register;

/// Effect constructor for replacing an output channel's content.
pub mod Replace;

/// Effect constructor for revealing (focusing) an output channel.
pub mod Reveal;
