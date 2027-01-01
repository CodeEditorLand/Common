//! # Configuration::Update: update a configuration value at a target scope
//!
//! ## Contract
//!
//! - `Fn(Key: String, ValueToSet: Value, TargetAsU32: u32, OverridesValue:
//!   Value, ScopeToLanguage: Option<bool>) -> Action::EffectActionRow<Arc<dyn
//!   Provider::ConfigurationProvider>, Common::Enum, ()>`: builds an effect
//!   that parses `TargetAsU32` into `Target::Enum` and `OverridesValue` into
//!   `Overrides::DTOOverrides`, then calls
//!   `Provider::ConfigurationProvider::UpdateConfigurationValue`.
//! - `MUST` parse both arguments before invoking the capability (mechanism: `?`
//!   on each parse `Result`).
//! - Refuses a `TargetAsU32` that does not decode into `Target::Enum`: returns
//!   `Common::Enum::InvalidArgument` naming `Target` and the unknown value
//!   (mechanism: explicit `match` over the declared discriminants, because the
//!   derived serde form of `Target::Enum` is the variant name, not the number).
//! - Refuses an `OverridesValue` that is not a valid `Overrides::DTOOverrides`:
//!   returns `Common::Enum::InvalidArgument` naming `OverridesValue` and the
//!   parse error (mechanism: `serde_json::from_value` + `map_err`).
//!
//! ## Limits
//!
//! - Does not validate `Key` or `ValueToSet`; `Provider::ConfigurationProvider`
//!   owns the write.
//! - Does not decode the target by a cast or through serde: `Target::Enum`
//!   serializes as variant names, so the numeric wire value is matched
//!   explicitly against the discriminants declared in `DTO::Target`.

/// Creates an effect that, when executed, will update a configuration value at
/// a specific key and target scope (e.g., User or Workspace settings).
/// Uses the `Provider::ConfigurationProvider` capability from the environment
/// to perform the operation, which will typically involve modifying a
/// `settings.json` file on disk.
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
/// An `Action::EffectActionRow` that resolves to `()` on success. The effect
/// returns `Common::Enum::InvalidArgument` when either argument does not parse.
pub fn Fn(
	Key: String,

	ValueToSet: Value,

	TargetAsU32: u32,

	OverridesValue: Value,

	ScopeToLanguage: Option<bool>,
) -> Action::EffectActionRow<
	Arc<dyn Provider::ConfigurationProvider>,
	Common::ErrorCommon,
	(),
> {
	Action::EffectActionRow::New(Arc::new(
		move |Capability: Arc<dyn Provider::ConfigurationProvider>| {
			let KeyClone = Key.clone();

			let ValueToSetClone = ValueToSet.clone();

			let OverridesValueClone = OverridesValue.clone();

			Box::pin(async move {
				Capability
				.UpdateConfigurationValue(
					KeyClone,

					ValueToSetClone,

					{
						let Eliminated:Target::Enum = match TargetAsU32 {
							1 => Target::Enum::UserLocal,

							2 => Target::Enum::User,

							3 => Target::Enum::Workspace,

							4 => Target::Enum::WorkspaceFolder,

							5 => Target::Enum::Default,

							6 => Target::Enum::Memory,

							7 => Target::Enum::Policy,

							Unknown => {
								return Err(Common::ErrorCommon::InvalidArgument {
									ArgumentName:"Target".to_string(),

									Reason:format!(
										"Failed to parse Target::Enum from u32 {}: unknown configuration target",

										Unknown
									),
								});
							},
						};

						Eliminated
					},

					{
						let Eliminated:Overrides::DTOOverrides =
							serde_json::from_value(OverridesValueClone)
								.map_err(|Error| {
									Common::ErrorCommon::InvalidArgument {
										ArgumentName:"OverridesValue"
											.to_string(),

										Reason:format!(
											"Failed to parse Overrides::DTOOverrides: {}",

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
		},
	))
}

#[cfg(test)]
#[path = "Update/Test.rs"]
mod Test;

use std::sync::Arc;

use serde_json::Value;

use super::{
	DTO::{Overrides, Target},
	Provider,
};
use crate::{Effect::Action, Error::Common};
