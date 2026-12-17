// File: Common/Source/Configuration/UpdateConfiguration.rs
// Role: Defines the `UpdateConfiguration` Action::Struct.
// Responsibilities:
//   - Provide a declarative effect for updating a configuration value in a
//     specific target scope.
//   - This effect abstracts the "what" (update a configuration) from the "how"
//     (the `Provider::Trait` implementation).

//! # UpdateConfiguration Effect
//!
//! ## What this is
//!
//! Declarative `Action::Struct` that updates a configuration key at a target
//! scope (User or Workspace settings) through `Provider::Trait`.
//!
//! ## What it refuses
//!
//! - A `TargetAsU32` that does not deserialize to `Target::Enum`, and an
//!   `OverridesValue` that is not a valid `Overrides::Struct`: returns
//!   `Common::Enum::InvalidArgument` naming the argument and the parse error.

use std::sync::Arc;

use serde_json::Value;

use super::{
	DTO::{Overrides, Target},
	Provider,
};
use crate::{Effect::Action, Error::Common};

/// Creates an effect that, when executed, will update a configuration value at
/// a specific key and target scope (e.g., User or Workspace settings).
/// Uses the `Provider::Trait` capability from the environment to perform
/// the operation, which will typically involve modifying a `settings.json` file
/// on disk.
///
/// # Parameters
///
/// * `Key`: The dot-separated configuration key to update.
/// * `ValueToSet`: The new `serde_json::Value` to set for the key.
/// * `TargetAsU32`: The integer representation of the `Target::Enum` enum, used
///   for cross-language serialization.
/// * `OverridesValue`: A DTO specifying scope overrides (e.g., for a specific
///   language).
/// * `ScopeToLanguage`: An optional flag related to language-specific settings.
///
/// # Returns
///
/// An `Action::Struct` that resolves to `()` on success.
pub fn Fn(
	Key:String,

	ValueToSet:Value,

	TargetAsU32:u32,

	OverridesValue:Value,

	ScopeToLanguage:Option<bool>,
) -> Action::Struct<Arc<dyn Provider::Trait>, Common::Enum, ()> {
	Action::Struct::New(Arc::new(move |Capability:Arc<dyn Provider::Trait>| {
		let KeyClone = Key.clone();

		let ValueToSetClone = ValueToSet.clone();

		let OverridesValueClone = OverridesValue.clone();

		let ScopeToLanguageClone = ScopeToLanguage;

		Box::pin(async move {
			// Deserialize the integer target into the enum.
			let TargetParsed:Target::Enum = serde_json::from_value(
				Value::from(TargetAsU32),
			)
			.map_err(|Error| {
				Common::Enum::InvalidArgument {
					ArgumentName:"Target".to_string(),

					Reason:format!(
						"Failed to parse Target::Enum from u32 {}: {}",
						TargetAsU32, Error
					),
				}
			})?;

			// Deserialize the overrides DTO.
			let OverridesParsed:Overrides::Struct = serde_json::from_value(
				OverridesValueClone,
			)
			.map_err(|Error| {
				Common::Enum::InvalidArgument {
					ArgumentName:"OverridesValue".to_string(),

					Reason:format!(
						"Failed to parse Overrides::Struct: {}",
						Error
					),
				}
			})?;

			Capability
				.UpdateConfigurationValue(
					KeyClone,
					ValueToSetClone,
					TargetParsed,
					OverridesParsed,
					ScopeToLanguageClone,
				)
				.await
		})
	}))
}
