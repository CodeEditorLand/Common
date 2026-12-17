//! # ExtensionManagement Service
//!
//! ## What this is
//!
//! The module interface for the Extension Management service contract, which
//! installs, uninstalls, activates and queries extensions; it declares the
//! `ExtensionManagement` namespace and its `Service` child.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file;
//!   `ExtensionManagement::Service` owns the extension contract and its
//!   refusals.
//! Schema index: `ExtensionManagement` declares the `ExtensionManagement`
//! namespace and its children.

/// Trait for discovering, parsing and querying installed extensions.
pub mod Service;
