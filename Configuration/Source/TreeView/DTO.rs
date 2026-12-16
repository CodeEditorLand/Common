//! # TreeView DTO Module
//!
//! Aggregates the Data Transfer Objects (DTOs) related to the TreeView
//! service.
//!
//! Schema index: `DTO` declares the `DTO` namespace and its children.

/// DTO for a single tree item (label, icon, collapsible state).
pub mod Item;

/// DTO for tree view options (showCollapseAll, etc.).
pub mod Options;
