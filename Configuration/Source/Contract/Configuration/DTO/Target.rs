//! # Configuration::DTO::Target: where a configuration write lands
//!
//! ## Contract
//!
//! - `Enum` declares Common's seven target levels (`UserLocal`=1 through
//!   `Policy`=7) for a configuration update.
//! - `MUST` translate between Common's numbering and the upstream
//!   `ConfigurationTarget` numberings through `Mapping`, not a numeric cast.
//! - Refuses an unknown variant name on deserialization (mechanism: derived
//!   `Deserialize`).
//!
//! ## Limits
//!
//! - Does not match VS Code's internal or public `ConfigurationTarget`
//!   numbering: `3` is `Workspace` here, `UserLocal` internally and
//!   `WorkspaceFolder` in the public API.
//! - Does not serialize the discriminants as integers: the derived `serde`
//!   representation is the variant name.
//! - Does not perform the translation itself: `Mapping` owns the checked
//!   conversion.
//!
//! Because: Common's own numbering differs from both upstream numberings, so
//! `Mapping` translates explicitly instead of casting.

/// The checked translation between Common's target numbering and the two
/// upstream `ConfigurationTarget` numberings.
#[path = "Target/Mapping.rs"]
pub mod Mapping;

/// An enum that defines the target level for a configuration update. This tells
/// the `Provider::ConfigurationProvider` which `settings.json` file or memory layer to
/// modify when a setting is changed.
///
/// The discriminants are Common's own numbering and differ from VS Code's
/// internal `ConfigurationTarget` (`3` is `Workspace` here and `UserLocal`
/// internally); `Mapping` owns the checked translation.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Enum {

	/// Target the user settings file for the local machine.
	UserLocal = 1,

	/// Target the user settings, potentially synced across machines.
	User = 2,

	/// Target the workspace settings file (e.g., `.vscode/settings.json`).
	Workspace = 3,

	/// Target a specific folder's settings in a multi-root workspace.
	WorkspaceFolder = 4,

	/// Target the default configuration layer.
	Default = 5,

	/// Target the in-memory configuration for the current session only.
	Memory = 6,

	/// Target the policy-enforced configuration; it has no internal write
	/// target.
	Policy = 7,
}

use serde::{Deserialize, Serialize};
