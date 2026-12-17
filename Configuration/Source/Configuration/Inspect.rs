//! # InspectConfiguration Effect
//!
//! ## What this is
//!
//! Declarative `Action::Struct` that inspects a configuration key across all
//! its sources (default, user, workspace) through `Inspector::Trait`.
//!
//! ## What it refuses
//!
//! - An `OverridesValue` that is not a valid `Overrides::Struct`: returns
//!   `Common::Enum::InvalidArgument` naming `OverridesValue` and the parse
//!   error.

// File: Common/Source/Configuration/InspectConfiguration.rs
// Role: Defines the `InspectConfiguration` Action::Struct.
// Responsibilities:
//   - Provide a declarative effect for inspecting a configuration's value
//     across all its sources.
//   - This effect abstracts the "what" (inspect a configuration) from the "how"
//     (the ConfigurationInspector implementation).

use std::sync::Arc;

use serde_json::Value;

use super::{
	DTO::{InspectResult, Overrides},
	Inspector,
};
use crate::{Effect::Action, Error::Common};

/// Creates an effect that, when executed, will inspect a configuration key to
/// get its value from all relevant sources (e.g., default, user, workspace).
/// Uses the `Inspector::Trait` capability from the environment to
/// perform the operation.
///
/// # Parameters
///
/// * `Key`: The dot-separated configuration key to inspect (e.g.,
///   "Editor.FontSize").
/// * `OverridesValue`: A `serde_json::Value` representing the
///   `Overrides::Struct`, which can specify a resource or language scope for
///   the inspection.
///
/// # Returns
///
/// An `Action::Struct` that resolves with an `Option<InspectResult::Struct>`,
/// containing the detailed breakdown of the configuration value from all
/// scopes.
pub fn Fn(
	Key:String,

	OverridesValue:Value,
) -> Action::Struct<
	Arc<dyn Inspector::Trait>,
	Common::Enum,
	Option<InspectResult::Struct>,
> {
	Action::Struct::New(Arc::new(
		move |Capability:Arc<dyn Inspector::Trait>| {
			let KeyClone = Key.clone();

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
					.InspectConfigurationValue(KeyClone, OverridesParsed)
					.await
			})
		},
	))
}
