//! # Configuration Service
//!
//! Defines the abstract contract for the Configuration service: the provider
//! and inspector traits, the DTOs they exchange, and `Action::Struct`
//! constructors for every configuration operation.
//!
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
