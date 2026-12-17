//! # TreeView DTO Module
//!
//! ## What this is
//!
//! The module interface for Data Transfer Objects of the TreeView service;
//! it declares the `DTO` namespace and its `Item` and `Options` children.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `DTO::Item` and
//!   `DTO::Options` own their shapes and refusals.
//! Schema index: `DTO` declares the `DTO` namespace and its children.

/// DTO for a single tree item (label, icon, collapsible state).
pub mod Item;

/// DTO for tree view options (showCollapseAll, etc.).
pub mod Options;
