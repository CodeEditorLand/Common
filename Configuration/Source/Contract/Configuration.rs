//! # Configuration: the configuration service contract
//!
//! ## Contract
//!
//! - Declares `DTO`, `Get`, `Inspector`, `Inspect`, `Provider` and `Update`.
//! - `MUST NOT` add a second read path: `Get` reaches values through
//!   `Provider::ConfigurationProvider`, and `Inspect` through
//!   `Inspector::ConfigurationInspector`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Configuration::Provider` and
//!   `Configuration::Inspector` own their contracts and refusals.
//!
//! Schema index: `Configuration` declares the `Configuration` namespace and its
//! children.

/// DTOs for the Configuration service.
#[path = "Configuration/DTO.rs"]
pub mod DTO;

/// Effect constructor for retrieving configuration values.
#[path = "Configuration/Get.rs"]
pub mod Get;

/// Trait for inspecting where a configuration value comes from.
#[path = "Configuration/Inspector.rs"]
pub mod Inspector;

/// Effect constructor for inspecting a configuration key across its scopes.
#[path = "Configuration/Inspect.rs"]
pub mod Inspect;

/// Trait for reading and writing configuration values.
#[path = "Configuration/Provider.rs"]
pub mod Provider;

/// Effect constructor for updating configuration values.
#[path = "Configuration/Update.rs"]
pub mod Update;
