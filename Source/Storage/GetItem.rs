//! # Storage::GetItem: read one Memento item
//!
//! ## What this is
//!
//! An `Action::Struct` that, when executed, retrieves an item from either global
//! or workspace-scoped Memento storage.
//!
//! ## Why it exists
//!
//! A caller states the key it wants; the environment supplies the store. The
//! effect reaches storage through the `Provider` contract, so the host keeps
//! ownership of the file layout.
//!
//! ## What it refuses
//!
//! - A missing key: an object without a `Key` string is an invalid argument,
//!   not a silent `None`.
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

/// Creates an effect that, when executed, will retrieve an item from either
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
/// An `Action::Struct` that resolves with an `Option<Value>`, containing the
/// retrieved value or `None` if the key does not exist.
pub fn Fn(
	TargetObjectValue:Value,
) -> Action::Struct<Arc<dyn Provider::Trait>, Common::Enum, Option<Value>> {
	Action::Struct::New(Arc::new(move |Capability:Arc<dyn Provider::Trait>| {
		let TargetObjectClone = TargetObjectValue.clone();

		Box::pin(async move {
			let IsGlobal = TargetObjectClone
				.get("Scope")
				.and_then(Value::as_bool)
				.unwrap_or(false);

			let KeyString = TargetObjectClone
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

			Capability.GetStorageValue(IsGlobal, &KeyString).await
		})
	}))
}
