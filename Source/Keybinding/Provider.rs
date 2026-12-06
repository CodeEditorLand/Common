//! # Keybinding::Provider: the keybinding-resolution contract
//!
//! ## What this is
//!
//! The abstract service contract for an environment component that can resolve
//! the final, effective keymap for the application by merging default and
//! user-defined keybindings.
//!
//! ## Why it exists
//!
//! A key press resolves against a merged map that no single file owns:
//! extension contributions, the default map and `keybindings.json`. One
//! contract names the merge so the UI never re-implements it.
//!
//! ## What it refuses
//!
//! - A partial map: the contract returns the resolved list, not one source of
//!   it.
//! - A renamed chord: the rule spellings are passed through verbatim.
//!
//! Exports: `Trait`.

use async_trait::async_trait;
use serde_json::Value;

use crate::{
	Environment,
	Error::Common,
};

/// An abstract service contract for an environment component that can resolve
/// the final, effective keymap for the application by merging default and
/// user-defined keybindings.
#[async_trait]
pub trait Trait: Environment::Trait + Send + Sync {
	/// Resolves and retrieves the complete list of active keybinding rules.
	///
	/// Reads default keybindings contributed by extensions, merges them with
	/// user-defined keybindings from `keybindings.json`, and returns the final
	/// list.
	///
	/// # Returns
	/// A `Result` containing a `Value` that is a JSON array of
	/// `KeybindingRuleDTO`s.
	async fn GetResolvedKeybinding(&self) -> Result<Value, Common::Enum>;
}
