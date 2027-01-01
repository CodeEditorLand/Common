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
//! - `GetAllKeybindings`, `AddKeybinding`, `RemoveKeybinding`,
//!   `LookupKeybinding`, `ResolveKeybinding` and `EvaluateWhenClause` are
//!   provided methods defaulting to an absent answer or an honest
//!   `Common::Enum::NotImplemented` refusal.
//!
//! ## Limits
//!
//! - The merge itself is implemented by the environment component; this module
//!   only declares the contract.
//!
//! Because: a key press resolves against a merged map that no single file
//! owns - extension contributions, the default map and `keybindings.json` -
//! so one contract names the merge instead of each UI re-implementing it.

/// An abstract service contract for an environment component that can resolve
/// the final, effective keymap for the application by merging default and
/// user-defined keybindings.
#[async_trait]
pub trait WorkbenchKeybinding:
	Environment::RuntimeEnvironment + Send + Sync {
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
	async fn GetResolvedKeybinding(&self)
	-> Result<Value, Common::ErrorCommon>;

	/// Returns every keybinding rule, resolved and unresolved.
	async fn GetAllKeybindings(&self) -> Result<Value, Common::ErrorCommon> {
		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Keybinding::GetAllKeybindings".to_string(),
		})
	}

	/// Adds a keybinding rule.
	async fn AddKeybinding(
		&self,

		Rule: Value,
	) -> Result<(), Common::ErrorCommon> {
		let _ = Rule;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Keybinding::AddKeybinding".to_string(),
		})
	}

	/// Removes a keybinding rule.
	async fn RemoveKeybinding(
		&self,

		Rule: Value,
	) -> Result<(), Common::ErrorCommon> {
		let _ = Rule;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Keybinding::RemoveKeybinding".to_string(),
		})
	}

	/// Looks up the keybinding for `Key` under `When`.
	async fn LookupKeybinding(
		&self,

		Key: String,

		When: Option<String>,
	) -> Result<Option<Value>, Common::ErrorCommon> {
		let _ = (Key, When);

		Ok(None)
	}

	/// Resolves `Key` under `When` to its command and arguments.
	async fn ResolveKeybinding(
		&self,

		Key: String,

		When: Option<String>,
	) -> Result<Option<Value>, Common::ErrorCommon> {
		let _ = (Key, When);

		Ok(None)
	}

	/// Evaluates a `when` clause expression.
	async fn EvaluateWhenClause(
		&self,

		When: String,
	) -> Result<bool, Common::ErrorCommon> {
		let _ = When;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Keybinding::EvaluateWhenClause".to_string(),
		})
	}
}

use async_trait::async_trait;
use serde_json::Value;

use crate::{Environment, Error::Common};
