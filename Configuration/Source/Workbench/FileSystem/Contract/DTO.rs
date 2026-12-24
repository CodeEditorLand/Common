//! # FileSystem::DTO: filesystem data transfer objects
//!
//! ## Contract
//!
//! - Declares `Stat` and `Type`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `DTO::Stat` and `DTO::Type` own
//!   their shapes and refusals.
//!
//! Schema index: `DTO` declares the `DTO` namespace and its children.

/// Serializable metadata for a filesystem entry.
pub mod Stat;

/// The file type vocabulary and its bitmask view.
pub mod Type;
