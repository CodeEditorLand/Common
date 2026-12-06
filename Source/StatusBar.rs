//! # StatusBar Service
//!
//! Defines the abstract contract for the StatusBar service, including the
//! provider trait, related Data Transfer Objects (DTOs), and `Action::Struct`
//! constructors for status bar operations.
//!
//! Schema index: `StatusBar` declares the `StatusBar` namespace and its
//! children.

/// Trait for managing status bar items and messages.
pub mod Provider;

/// DTOs for the StatusBar service.
pub mod DTO;
