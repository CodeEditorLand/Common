//! # TreeView: the TreeView service namespace
//!
//! ## Contract
//!
//! - Declares the `TreeView` namespace and its children `DTO` and `Provider`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `TreeView::Provider` owns the
//!   tree-data contract and its refusals, `TreeView::DTO` owns the item and
//!   options shapes.
//! Schema index: `TreeView` declares the `TreeView` namespace and its children.

/// DTOs for the TreeView service.
pub mod DTO;

/// Trait for providing tree data to sidebar views.
pub mod Provider;
