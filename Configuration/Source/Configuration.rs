//! # Configuration: the configuration service contract
//!
//! ## Contract
//!
//! - Declares `DTO`, `Get`, `Inspector`, `Inspect`, `Provider` and `Update`.
//! - `MUST NOT` add a second read path: `Get` reaches values through
//!   `Provider::Trait`, and `Inspect` through `Inspector::Trait`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Configuration::Provider` and
//!   `Configuration::Inspector` own their contracts and refusals.
//!
//! Schema index: `Configuration` declares the `Configuration` namespace and its
//! children.

/// DTOs for the Configuration service.
pub mod DTO;

/// Effect constructor for retrieving configuration values.
pub mod Get;

/// Trait for inspecting where a configuration value comes from.
pub mod Inspector;

/// Effect constructor for inspecting a configuration key across its scopes.
pub mod Inspect;

/// Trait for reading and writing configuration values.
pub mod Provider;

/// Effect constructor for updating configuration values.
pub mod Update;
