//! # Keybinding Service
//!
//! ## What this is
//!
//! The module interface for the Keybinding service contract; it declares the
//! `Keybinding` namespace and its `Provider` child.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `Keybinding::Provider`
//!   owns shortcut resolution and its refusals.
//! Schema index: `Keybinding` declares the `Keybinding` namespace and its
//! children.

/// Trait for resolving and managing keyboard shortcuts.
pub mod Provider;
