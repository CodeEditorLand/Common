//! # CustomEditor Service
//!
//! ## What this is
//!
//! The module interface for the Custom Editor service contract, which lets
//! extensions provide Webview-based editors for specific file types; it
//! declares the `CustomEditor` namespace and its `Provider` child.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `CustomEditor::Provider`
//!   owns the editor contract and its refusals.
//! Schema index: `CustomEditor` declares the `CustomEditor` namespace and its
//! children.

/// Trait for providing custom editor implementations for specific file types.
pub mod Provider;
