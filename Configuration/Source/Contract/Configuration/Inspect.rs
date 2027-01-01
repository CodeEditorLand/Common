//! # Configuration::Inspect: inspect a configuration key across scopes
//!
//! ## Contract
//!
//! - `Fn(Key: String, OverridesValue: Value) -> Action::EffectActionRow<
//!   Arc<dyn Inspector::ConfigurationInspector>, Common::Enum,
//!   Option<InspectResult::DTOInspectResult>>`: builds an effect that parses
//!   `OverridesValue` into `Overrides::DTOOverrides` and calls
//!   `Inspector::ConfigurationInspector::InspectConfigurationValue(Key,
//!   Overrides)`.
//! - `MUST` parse the overrides before invoking the capability (mechanism: `?`
//!   on the parse `Result`).
//! - Refuses an `OverridesValue` that is not a valid `Overrides::DTOOverrides`:
//!   returns `Common::Enum::InvalidArgument` naming `OverridesValue` and the
//!   parse error (mechanism: `serde_json::from_value` + `map_err`).
//!
//! ## Limits
//!
//! - Does not resolve the key or its precedence itself:
//!   `Inspector::ConfigurationInspector` owns the per-scope breakdown.
//! - Does not distinguish a missing key from an inspection that found none
//!   beyond the `Option` returned by the capability.

/// Creates an effect that, when executed, will inspect a configuration key to
/// get its value from all relevant sources (e.g., default, user, workspace).
/// Uses the `Inspector::ConfigurationInspector` capability from the environment
/// to perform the operation.
///
/// # Parameters
///
/// * `Key`: The dot-separated configuration key to inspect (e.g.,
///   "Editor.FontSize").
/// * `OverridesValue`: A `serde_json::Value` representing the
///   `Overrides::DTOOverrides`, which can specify a resource or language scope
///   for the inspection.
///
/// # Returns
///
/// An `Action::EffectActionRow` that resolves with an
/// `Option<InspectResult::DTOInspectResult>`, containing the detailed breakdown
/// of the configuration value from all scopes. The effect returns
/// `Common::Enum::InvalidArgument` when `OverridesValue` does not parse.
pub fn Fn(
	Key: String,

	OverridesValue: Value,
) -> Action::EffectActionRow<
	Arc<dyn Inspector::ConfigurationInspector>,
	Common::ErrorCommon,
	Option<InspectResult::DTOInspectResult>,
> {
	Action::EffectActionRow::New(Arc::new(
		move |Capability: Arc<dyn Inspector::ConfigurationInspector>| {
			let KeyClone = Key.clone();

			let OverridesValueClone = OverridesValue.clone();

			Box::pin(async move {
				Capability
					.InspectConfigurationValue(KeyClone, {
						let Eliminated: Overrides::DTOOverrides =
							serde_json::from_value(OverridesValueClone)
								.map_err(|Error| {
									Common::ErrorCommon::InvalidArgument {
										ArgumentName: "OverridesValue"
											.to_string(),

										Reason: format!(
											"Failed to parse Overrides::DTOOverrides: {}",
											Error
										),
									}
								})?;

						Eliminated
					})
					.await
			})
		},
	))
}

use std::sync::Arc;

use serde_json::Value;

use super::{
	DTO::{InspectResult, Overrides},
	Inspector,
};
use crate::{Effect::Action, Error::Common};
