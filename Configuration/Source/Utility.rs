//! # Common Utility Module
//!
//! ## What this is
//!
//! The module interface for shared helpers used across the `Common` crate; it
//! declares the `Utility` namespace and its `Serialization` child.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `Utility::Serialization`
//!   owns the helper contract and its refusals.
//! Schema index: `Utility` declares the `Utility` namespace and its children.

/// Shared serialization utilities for JSON and other formats.
pub mod Serialization;
