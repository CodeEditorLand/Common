//! # Terminal Service
//!
//! ## What this is
//!
//! The module interface for the integrated Terminal service contract: its
//! `Provider` trait and the `Action::Struct` constructors for terminal
//! operations; it declares the `Terminal` namespace and its children.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `Terminal::Provider` and
//!   `Terminal::Create` own their contracts and refusals.
//! Schema index: `Terminal` declares the `Terminal` namespace and its children.

/// Effect constructor for creating a new terminal.
pub mod Create;

/// Trait for creating and managing terminal instances.
pub mod Provider;
