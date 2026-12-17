//! # StatusBar Service
//!
//! ## What this is
//!
//! The module interface for the StatusBar service contract: its `Provider`
//! trait and `DTO` children; it declares the `StatusBar` namespace.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `StatusBar::Provider`
//!   owns the status-bar contract and its refusals.
//! Schema index: `StatusBar` declares the `StatusBar` namespace and its
//! children.

/// Trait for managing status bar items and messages.
pub mod Provider;

/// DTOs for the StatusBar service.
pub mod DTO;
