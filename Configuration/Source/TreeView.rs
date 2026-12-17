//! # TreeView Service
//!
//! ## What this is
//!
//! The module interface for the TreeView service contract: its `Provider`
//! trait and `DTO` children; it declares the `TreeView` namespace.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `TreeView::Provider` owns
//!   the tree-data contract and its refusals.
//! Schema index: `TreeView` declares the `TreeView` namespace and its children.

/// DTOs for the TreeView service.
pub mod DTO;

/// Trait for providing tree data to sidebar views.
pub mod Provider;
