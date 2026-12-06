//! # Terminal Service
//!
//! Defines the abstract contract for the integrated Terminal service, including
//! the provider trait and `Action::Struct` constructors for every
//! terminal-related operation.
//!
//! Schema index: `Terminal` declares the `Terminal` namespace and its children.

/// Effect constructor for creating a new terminal.
pub mod Create;

/// Trait for creating and managing terminal instances.
pub mod Provider;
