//! # GetConfiguration Effect
//!
//! ## What this is
//!
//! Declarative `Action::Struct` that retrieves the final, merged configuration
//! value or section from a `Provider::Trait`, applying the given
//! `Overrides::Struct`.
//!
//! ## What it refuses
//!
//! - An `OverridesValue` that is not a valid `Overrides::Struct`: returns
//!   `Common::Enum::InvalidArgument` naming `OverridesValue` and the parse
//!   error.

// File: Common/Source/Configuration/GetConfiguration.rs
// Role: Defines the `GetConfiguration` Action::Struct.
// Responsibilities:
//   - Provide a declarative effect for retrieving a merged configuration value
//     or section.
//   - This effect abstracts the "what" (get a configuration) from the "how"
//     (the `Provider::Trait` implementation).

use std::sync::Arc;

use serde_json::Value;

use super::{DTO::Overrides, Provider};
use crate::{Effect::Action, Error::Common};

/// Creates an effect that, when executed, will retrieve the final, merged
/// configuration value for a given section, applying any specified overrides.
/// Uses the `Provider::Trait` capability from the environment to perform
/// the operation.
///
/// # Parameters
///
/// * `Section`: An optional, dot-separated key to a specific configuration
///   section. If `None`, the entire configuration object is returned.
/// * `OverridesValue`: A `serde_json::Value` representing the
///   `Overrides::Struct`, which can specify a resource or language scope.
///
/// # Returns
///
/// An `Action::Struct` that resolves with a `serde_json::Value` containing the
/// requested configuration.
pub fn Fn(
	Section:Option<String>,

	OverridesValue:Value,
) -> Action::Struct<Arc<dyn Provider::Trait>, Common::Enum, Value> {
	Action::Struct::New(Arc::new(move |Capability:Arc<dyn Provider::Trait>| {
		let SectionClone = Section.clone();

		let OverridesValueClone = OverridesValue.clone();

		Box::pin(async move {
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
				.GetConfigurationValue(SectionClone, OverridesParsed)
				.await
		})
	}))
}
