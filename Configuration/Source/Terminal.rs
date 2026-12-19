//! # Terminal: the integrated-terminal service contract
//!
//! ## Contract
//!
//! - Declares `Create` and `Provider`: `Create::Fn` builds the effect that
//!   requests a new terminal and `Provider::Trait` is the host capability that
//!   performs terminal operations.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Terminal::Provider` and
//!   `Terminal::Create` own their contracts and refusals.
//!
//! Schema index: `Terminal` declares the `Terminal` namespace and its children.

/// Effect constructor for creating a new terminal.
pub mod Create;

/// Trait for creating and managing terminal instances.
pub mod Provider;
