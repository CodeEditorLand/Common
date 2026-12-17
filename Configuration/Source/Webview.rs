//! # Webview Service
//!
//! ## What this is
//!
//! The module interface for the Webview service contract: its `Provider`
//! trait and `DTO` children; it declares the `Webview` namespace.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `Webview::Provider`
//!   owns the webview contract and its refusals.
//! Schema index: `Webview` declares the `Webview` namespace and its children.

/// Trait for creating and managing webview instances.
pub mod Provider;

/// DTOs for the Webview service.
pub mod DTO;
