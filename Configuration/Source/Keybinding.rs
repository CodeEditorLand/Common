//! # Keybinding: the keybinding-resolution contract
//!
//! ## Contract
//!
//! - `GetResolvedKeybinding(&self) -> Result<Value, Common::Enum>`: resolve the
//!   complete active keybinding list by merging extension defaults with
//!   user-defined keybindings from `keybindings.json`.
//! - `MUST` return the resolved list as a JSON array of `KeybindingRuleDTO`
//!   values, not one source of it.
//! - `MUST` pass rule spellings through verbatim.
//! - Refuses a failed resolution with `Err(Common::Enum)` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - The merge itself is implemented by the environment component; this module
//!   only declares the contract.
//!
//! Because: a key press resolves against a merged map that no single file
//! owns - extension contributions, the default map and `keybindings.json` -
//! so one contract names the merge instead of each UI re-implementing it.

use async_trait::async_trait;

use serde_json::Value;

use crate::{Environment, Error::Common};

/// An abstract service contract for an environment component that can resolve
/// the final, effective keymap for the application by merging default and
/// user-defined keybindings.
#[async_trait]
pub trait Trait: Environment::Trait + Send + Sync {

	/// Resolves the complete list of active keybinding rules.
	///
	/// Reads default keybindings contributed by extensions, merges them with
	/// user-defined keybindings from `keybindings.json`, and returns the final
	/// list as a JSON array of `KeybindingRuleDTO`s.
	///
	/// # Errors
	///
	/// Returns `Err(Common::Enum)` when the environment cannot resolve the
	/// merged keybindings.
	async fn GetResolvedKeybinding(&self) -> Result<Value, Common::Enum>;
}
