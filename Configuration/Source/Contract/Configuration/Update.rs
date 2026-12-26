//! # Configuration::Update: update a configuration value at a target scope
//!
//! ## Contract
//!
//! - `Fn(Key: String, ValueToSet: Value, TargetAsU32: u32, OverridesValue:
//!   Value, ScopeToLanguage: Option<bool>) -> Action::Struct<Arc<dyn
//!   Provider::Trait>, Common::Enum, ()>`: builds an effect that parses
//!   `TargetAsU32` into `Target::Enum` and `OverridesValue` into
//!   `Overrides::Struct`, then calls
//!   `Provider::Trait::UpdateConfigurationValue`.
//! - `MUST` parse both arguments before invoking the capability (mechanism: `?`
//!   on each parse `Result`).
//! - Refuses a `TargetAsU32` that does not decode into `Target::Enum`: returns
//!   `Common::Enum::InvalidArgument` naming `Target` and the parse error
//!   (mechanism: `serde_json::from_value` + `map_err`).
//! - Refuses an `OverridesValue` that is not a valid `Overrides::Struct`:
//!   returns `Common::Enum::InvalidArgument` naming `OverridesValue` and the
//!   parse error (mechanism: `serde_json::from_value` + `map_err`).
//!
//! ## Limits
//!
//! - Does not validate `Key` or `ValueToSet`; `Provider::Trait` owns the write.
//! - Does not decode the target by a numeric cast: decoding uses `serde_json`'s
//!   derived enum representation for `Target::Enum`.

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
/// An `Action::Struct` that resolves to `()` on success. The effect returns
/// `Common::Enum::InvalidArgument` when either argument does not parse.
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

		Box::pin(async move {
			Capability
				.UpdateConfigurationValue(
					KeyClone,

					ValueToSetClone,

					{
						let Eliminated:Target::Enum =
							serde_json::from_value(Value::from(TargetAsU32))
								.map_err(|Error| {
									Common::Enum::InvalidArgument {
										ArgumentName:"Target".to_string(),

										Reason:format!(
											"Failed to parse Target::Enum from u32 {}: {}",

											TargetAsU32, Error
										),
									}
								})?;

						Eliminated
					},

					{
						let Eliminated:Overrides::Struct =
							serde_json::from_value(OverridesValueClone)
								.map_err(|Error| {
									Common::Enum::InvalidArgument {
										ArgumentName:"OverridesValue"
											.to_string(),

										Reason:format!(
											"Failed to parse Overrides::Struct: {}",

											Error
										),
									}
								})?;

						Eliminated
					},

					ScopeToLanguage,
				)
				.await
		})
	}))
}

use std::sync::Arc;

use serde_json::Value;

use super::{
	DTO::{Overrides, Target},
	Provider,
};

use crate::{Effect::Action, Error::Common};
