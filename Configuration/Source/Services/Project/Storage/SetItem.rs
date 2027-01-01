//! # Storage::SetItem: write or delete one Memento item
//!
//! ## Contract
//!
//! - `Fn(TargetObjectValue, ValueToSet) -> Action::EffectActionRow<Arc<dyn
//!   Provider::StorageProviderTrait>, Common::Enum, ()>`: builds an effect that
//!   reads `Scope` (boolean, default `false`) and `Key` (string) from the
//!   target object and calls
//!   `Provider::StorageProviderTrait::UpdateStorageValue`.
//! - `MUST` treat a JSON `null` `ValueToSet` as deletion: the effect passes
//!   `None` to `UpdateStorageValue` (mechanism: `is_null()` match).
//! - Refuses a target object without a `Key` string with
//!   `Common::Enum::InvalidArgument { ArgumentName: "TargetObject.Key" }`
//!   (mechanism: `ok_or_else` and `?`).
//! - Refuses a non-boolean, non-null `Scope` with
//!   `Common::Enum::InvalidArgument { ArgumentName: "TargetObject.Scope" }`;
//!   absent or null `Scope` reads as workspace scope.
//!
//! ## Limits
//!
//! - Cannot store a JSON `null` as a value: a null always deletes the key.
//! - Legacy per-key model: `GetAllStorage` and `SetAllStorage` supersede it for
//!   Cocoon.

/// Creates an effect that, when executed, will set or update an item in either
/// global or workspace-scoped Memento storage.
///
/// # Parameters
/// * `TargetObjectValue`: A `serde_json::Value` expected to be an object with
///   the following fields:
///     - `Scope` (boolean, optional): `true` for global scope, `false` or
///       absent for workspace scope.
///     - `Key` (string, required): The key of the item to set or update.
/// * `ValueToSet`: The `serde_json::Value` to store. If this value is
///   `Value::Null`, the effect will delete the item from storage.
///
/// # Returns
/// An `Action::EffectActionRow` that resolves to `()` on success.
///
/// # Errors
///
/// The returned effect fails with `Common::Enum::InvalidArgument` when
/// `TargetObjectValue` has no string `Key` field.
pub fn Fn(
	TargetObjectValue: Value,

	ValueToSet: Value,
) -> Action::EffectActionRow<
	Arc<dyn Provider::StorageProviderTrait>,
	Common::ErrorCommon,
	(),
> {
	Action::EffectActionRow::New(Arc::new(
		move |Capability: Arc<dyn Provider::StorageProviderTrait>| {
			let TargetObjectClone = TargetObjectValue.clone();

			let ValueToSetClone = ValueToSet.clone();

			Box::pin(async move {
				let IsGlobal = match TargetObjectClone.get("Scope") {
					None | Some(Value::Null) => false,

					Some(Value::Bool(Flag)) => *Flag,

					Some(_) => {
						return Err(Common::ErrorCommon::InvalidArgument {
							ArgumentName: "TargetObject.Scope".to_string(),

							Reason: "Expected a boolean 'Scope' field in \
						        TargetObject."
								.to_string(),
						});
					},
				};

				let Key = C!(TargetObjectClone |> Key("Key") |> Texted)
					.ok_or_else(|| {
						Common::ErrorCommon::InvalidArgument {
							ArgumentName: "TargetObject.Key".to_string(),

							Reason:
								"Expected a 'Key' string field in TargetObject."
									.to_string(),
						}
					})?
					.to_string();

				// A JSON null from the caller signals deletion to the provider.
				let ValueToStore = if ValueToSetClone.is_null() {
					None
				} else {
					Some(ValueToSetClone)
				};

				Capability.UpdateStorageValue(IsGlobal, Key, ValueToStore).await
			})
		},
	))
}

use std::sync::Arc;

use serde_json::Value;

use super::Provider;
use crate::{Effect::Action, Error::Common};
