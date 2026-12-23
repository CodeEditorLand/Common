//! # Configuration::DTO: the configuration DTOs
//!
//! ## Contract
//!
//! - Declares `Initialization`, `InspectResult`, `Overrides`, `ProviderScope`,
//!   `Scope`, `Target` and `Update`.
//! - `MUST` carry `camelCase` field names on the wire: `Initialization`,
//!   `InspectResult`, `Overrides` and `Update` each derive
//!   `Serialize`/`Deserialize` with `rename_all = "camelCase"`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its shape and
//!   refusals.
//!
//! Schema index: `DTO` declares the `Configuration::DTO` namespace and its
//! children.

/// DTO for initializing configuration values.
pub mod Initialization;

/// DTO for the result of a configuration inspection.
pub mod InspectResult;

/// DTO for specifying configuration overrides (resource, language scopes).
pub mod Overrides;

/// Enum for the provider-side configuration scope (`Global`, `Workspace`,
/// `Folder`).
pub mod ProviderScope;

/// Enum for the configuration scope a value is resolved against.
pub mod Scope;

/// Enum for identifying the target of a configuration update.
pub mod Target;

/// DTO for one configuration update (key, value and scope).
pub mod Update;
