//! # Configuration::Get: retrieve a merged configuration value
//!
//! ## Contract
//!
//! - `Fn(Section: Option<String>, OverridesValue: Value) ->
//!   Action::EffectActionRow< Arc<dyn Provider::ConfigurationProvider>,
//!   Common::Enum, Value>`: builds an effect that parses `OverridesValue` into
//!   `Overrides::DTOOverrides` and calls
//!   `Provider::ConfigurationProvider::GetConfigurationValue(Section,
//!   Overrides)`.
//! - `MUST` parse the overrides before invoking the capability (mechanism: `?`
//!   on the parse `Result`).
//! - Refuses an `OverridesValue` that is not a valid `Overrides::DTOOverrides`:
//!   returns `Common::Enum::InvalidArgument` naming `OverridesValue` and the
//!   parse error (mechanism: `serde_json::from_value` + `map_err`).
//!
//! ## Limits
//!
//! - Does not resolve configuration or precedence itself:
//!   `Provider::ConfigurationProvider` owns the merge.
//! - Does not validate `Section` or guarantee that a value exists.

/// Creates an effect that, when executed, will retrieve the final, merged
/// configuration value for a given section, applying any specified overrides.
/// Uses the `Provider::ConfigurationProvider` capability from the environment
/// to perform the operation.
///
/// # Parameters
///
/// * `Section`: An optional, dot-separated key to a specific configuration
///   section. If `None`, the entire configuration object is returned.
/// * `OverridesValue`: A `serde_json::Value` representing the
///   `Overrides::DTOOverrides`, which can specify a resource or language scope.
///
/// # Returns
///
/// An `Action::EffectActionRow` that resolves with a `serde_json::Value`
/// containing the requested configuration. The effect returns
/// `Common::Enum::InvalidArgument` when `OverridesValue` does not parse.
pub fn Fn(
	Section: Option<String>,

	OverridesValue: Value,
) -> Action::EffectActionRow<
	Arc<dyn Provider::ConfigurationProvider>,
	Common::ErrorCommon,
	Value,
> {
	Action::EffectActionRow::New(Arc::new(
		move |Capability: Arc<dyn Provider::ConfigurationProvider>| {
			let SectionClone = Section.clone();

			let OverridesValueClone = OverridesValue.clone();

			Box::pin(async move {
				Capability
					.GetConfigurationValue(SectionClone, {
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

use super::{DTO::Overrides, Provider};
use crate::{Effect::Action, Error::Common};
