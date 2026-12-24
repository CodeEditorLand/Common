//! # StatusBar: the status-bar contract
//!
//! ## Contract
//!
//! - Schema index: declares the `StatusBar` namespace and its `DTO` and
//!   `Provider` children only.
//! - `MUST NOT` define items here; each child owns its shapes and refusals.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `StatusBar::Provider` owns the
//!   status-bar contract, `StatusBar::DTO` the item shape.

/// Trait for managing status bar items and messages.
pub mod Provider;

/// DTOs for the StatusBar service.
pub mod DTO;
