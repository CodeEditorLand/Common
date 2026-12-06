//! # Storage::SetItem: write or delete one Memento item
//!
//! ## What this is
//!
//! An `Action::Struct` that, when executed, sets, updates or deletes an item in
//! either global or workspace-scoped Memento storage.
//!
//! ## Why it exists
//!
//! A caller states the key and the value; the environment supplies the store.
//! A JSON null is the deletion signal, so one effect covers both writes.
//!
//! ## What it refuses
//!
//! - A missing key: an object without a `Key` string is an invalid argument.
//!
//! This effect belongs to the legacy per-key model. The batch-oriented model
//! (`GetAllStorage`, `SetAllStorage`) supersedes it for Cocoon; it is kept for
//! the remaining callers until fully deprecated.
//!
//! Exports: `Fn`.

use std::sync::Arc;

use serde_json::Value;

use super::Provider;
use crate::{
	Effect::Action,
	Error::Common,
};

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
/// An `Action::Struct` that resolves to `()` on success.
pub fn Fn(
	TargetObjectValue:Value,

	ValueToSet:Value,
) -> Action::Struct<Arc<dyn Provider::Trait>, Common::Enum, ()> {
	Action::Struct::New(Arc::new(move |Capability:Arc<dyn Provider::Trait>| {
		let TargetObjectClone = TargetObjectValue.clone();

		let ValueToSetClone = ValueToSet.clone();

		Box::pin(async move {
			let IsGlobal = TargetObjectClone
				.get("Scope")
				.and_then(Value::as_bool)
				.unwrap_or(false);

			let Key = TargetObjectClone
				.get("Key")
				.and_then(Value::as_str)
				.ok_or_else(|| {
					Common::Enum::InvalidArgument {
						ArgumentName:"TargetObject.Key".to_string(),

						Reason:"Expected a 'Key' string field in TargetObject."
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
	}))
}
