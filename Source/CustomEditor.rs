//! # CustomEditor Service
//!
//! Defines the abstract contract for the Custom Editor service, which allows
//! extensions to provide custom, Webview-based editors for specific file
//! types.
//!
//! Schema index: `CustomEditor` declares the `CustomEditor` namespace and its
//! children.

/// Trait for providing custom editor implementations for specific file types.
pub mod Provider;
