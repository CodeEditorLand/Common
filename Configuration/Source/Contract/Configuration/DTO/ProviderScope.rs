//! # Configuration::DTO::ProviderScope: the provider-side configuration scope
//!
//! ## Contract
//!
//! - `DTOProviderScope` declares the provider-side configuration scope with variants
//!   `Global`, `Workspace` and `Folder`.
//! - `MUST` serialize variant names verbatim as `Global`, `Workspace` and
//!   `Folder` (mechanism: derived `Serialize`/`Deserialize`).
//! - Distinct from `Configuration::DTO::Scope`: that enum is VS Code's internal
//!   configuration scope (`Application` through `MachineOverridable`); this one
//!   is the `RPC::Configuration::ConfigurationScope` provider wire enum.
//!
//! ## Limits
//!
//! - Does not define precedence or resolution between scopes; it only names
//!   them.

/// Configuration scope: Global, Workspace, or Folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DTOProviderScope {

	/// Global configuration scope.
	Global,

	/// Workspace configuration scope.
	Workspace,

	/// Folder configuration scope.
	Folder,
}

use serde::{Deserialize, Serialize};
