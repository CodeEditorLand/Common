//! # Storage::GetItem: read one Memento item
//!
//! ## Contract
//!
//! - `Fn(TargetObjectValue) -> Action::EffectActionRow<Arc<dyn
//!   Provider::StorageProviderTrait>, Common::Enum, Option<Value>>`: builds an
//!   effect that reads `Scope` (boolean, default `false`) and `Key` (string)
//!   from the target object and calls
//!   `Provider::StorageProviderTrait::GetStorageValue`.
//! - Refuses a target object without a `Key` string with
//!   `Common::Enum::InvalidArgument { ArgumentName: "TargetObject.Key" }`
//!   (mechanism: `ok_or_else` and `?`).
//! - Refuses a non-boolean, non-null `Scope` with
//!   `Common::Enum::InvalidArgument { ArgumentName: "TargetObject.Scope" }`;
//!   absent or null `Scope` reads as workspace scope.
//!
//! ## Limits
//!
//! - Legacy per-key model: `GetAllStorage` and `SetAllStorage` supersede it for
//!   Cocoon.

/// Creates an effect that, when executed, retrieves an item from either
/// global or workspace-scoped Memento storage.
///
/// # Parameters
/// * `TargetObjectValue`: A `serde_json::Value` expected to be an object with
///   the following fields:
///     - `Scope` (boolean, optional): `true` for global scope, `false` or
///       absent for workspace scope.
///     - `Key` (string, required): The key of the item to retrieve.
///
/// # Returns
/// An `Action::EffectActionRow` that resolves with an `Option<Value>`,
/// containing the retrieved value or `None` if the key does not exist.
///
/// # Errors
///
/// The returned effect fails with `Common::Enum::InvalidArgument` when
/// `TargetObjectValue` has no string `Key` field.
pub fn Fn(
	TargetObjectValue: Value,
) -> Action::EffectActionRow<
	Arc<dyn Provider::StorageProviderTrait>,
	Common::ErrorCommon,
	Option<Value>,
> {
	Action::EffectActionRow::New(Arc::new(
		move |Capability: Arc<dyn Provider::StorageProviderTrait>| {
			let TargetObjectClone = TargetObjectValue.clone();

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

				let KeyString = C!(TargetObjectClone |> Key("Key") |> Texted)
					.ok_or_else(|| {
						Common::ErrorCommon::InvalidArgument {
							ArgumentName: "TargetObject.Key".to_string(),

							Reason:
								"Expected a 'Key' string field in TargetObject."
									.to_string(),
						}
					})?
					.to_string();

				Capability.GetStorageValue(IsGlobal, &KeyString).await
			})
		},
	))
}

use std::sync::Arc;

use serde_json::Value;

use super::Provider;
use crate::{Effect::Action, Error::Common};
