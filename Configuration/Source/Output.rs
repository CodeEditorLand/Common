//! # Output Service
//!
//! ## What this is
//!
//! The module interface for the Output Channel service contract: the
//! `Manager` trait and the `Append`, `Clear`, `Close`, `Dispose`, `Register`,
//! `Replace` and `Reveal` constructors; it declares the `Output` namespace
//! and its children.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `Output::Manager` owns
//!   the channel contract and its refusals.
//! Schema index: `Output` declares the `Output` namespace and its children.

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
