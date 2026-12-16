//! # ExtensionManagement Service
//!
//! Defines the abstract contract for the Extension Management service,
//! responsible for installing, uninstalling, activating, and querying
//! extensions.
//!
//! Schema index: `ExtensionManagement` declares the `ExtensionManagement`
//! namespace and its children.

/// Trait for discovering, parsing and querying installed extensions.
pub mod Service;
