//! # StatusBar DTO Module
//!
//! ## What this is
//!
//! The module interface for Data Transfer Objects of the StatusBar service;
//! it declares the `DTO` namespace and its `Entry` child.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `DTO::Entry` owns the
//!   entry shape and its refusals.
//! Schema index: `DTO` declares the `DTO` namespace and its children.

/// DTO for a status bar entry (text, tooltip, color, priority).
pub mod Entry;
