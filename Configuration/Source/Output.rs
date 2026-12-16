//! # Output Service
//!
//! Defines the abstract contract for the Output Channel service, including the
//! manager trait and `Action::Struct` constructors for every output channel
//! operation.
//!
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
