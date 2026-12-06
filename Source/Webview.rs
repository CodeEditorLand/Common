//! # Webview Service
//!
//! Defines the abstract contract for the Webview service, including the
//! provider trait, related Data Transfer Objects (DTOs), and `Action::Struct`
//! constructors for every Webview operation.
//!
//! Schema index: `Webview` declares the `Webview` namespace and its children.

/// Trait for creating and managing webview instances.
pub mod Provider;

/// DTOs for the Webview service.
pub mod DTO;
