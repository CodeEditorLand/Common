//! # Search Service
//!
//! ## What this is
//!
//! The module interface for the Search service contract; it declares the
//! `Search` namespace and its `Provider` trait.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `Search::Provider` owns
//!   the search contract and its refusals.
//! Schema index: `Search` declares the `Search` namespace and its children.

/// Trait for searching files and content in the workspace.
pub mod Provider;
