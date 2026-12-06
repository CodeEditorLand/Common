//! # TreeView Service
//!
//! Defines the abstract contract for the TreeView service, including the
//! provider trait, related Data Transfer Objects (DTOs), and `Action::Struct`
//! constructors for every tree view operation.
//!
//! Schema index: `TreeView` declares the `TreeView` namespace and its children.

/// DTOs for the TreeView service.
pub mod DTO;

/// Trait for providing tree data to sidebar views.
pub mod Provider;
