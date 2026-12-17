//! # Configuration Service
//!
//! ## What this is
//!
//! The module interface for the Configuration service contract: the `Provider`
//! and `Inspector` traits, their DTOs, and the `Get`, `Inspect` and `Update`
//! constructors; it declares the `Configuration` namespace and its children.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `Configuration::Provider`
//!   and `Configuration::Inspector` own their contracts and refusals.
//! Schema index: `Configuration` declares the `Configuration` namespace and its
//! children.

/// DTOs for the Configuration service.
pub mod DTO;

/// Effect constructor for retrieving configuration values.
pub mod Get;

/// Trait for inspecting where a configuration value comes from.
pub mod Inspector;

/// Effect constructor for inspecting configuration metadata.
pub mod Inspect;

/// Trait for reading and writing configuration values.
pub mod Provider;

/// Effect constructor for updating configuration values.
pub mod Update;
