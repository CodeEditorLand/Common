//! # Global DTO Module
//!
//! ## What this is
//!
//! The module interface for Data Transfer Objects shared by more than one
//! service; it declares the `DTO` namespace and its `WorkspaceEdit` child.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `DTO::WorkspaceEdit` owns
//!   the edit shape and its refusals.
//! Schema index: `DTO` declares the `DTO` namespace and its children.

/// DTO for an edit to a workspace (text edits, file operations).
pub mod WorkspaceEdit;
