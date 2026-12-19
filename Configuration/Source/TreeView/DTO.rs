//! # TreeView::DTO: Data Transfer Objects for tree views
//!
//! ## Contract
//!
//! - Declares the `DTO` namespace and its children `Item` and `Options`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `DTO::Item` and `DTO::Options`
//!   own their shapes and refusals.
//! Schema index: `DTO` declares the `DTO` namespace and its children.

/// DTO for a single tree item (label, icon, collapsible state).
pub mod Item;

/// DTO for tree view options (showCollapseAll, etc.).
pub mod Options;
