//! # ProvideCallHierarchy Effect
//!
//! ## What this is
//!
//! Declarative `Action::Struct` that requests call-hierarchy incoming calls
//! for an item from the `Registry::Trait` capability.
//!
//! ## What it refuses
//!
//! - Nothing locally: `ProvideCallHierarchyIncomingCalls` returns its own
//!   error through `Common::Enum`.

use std::sync::Arc;

use serde_json::Value;

use super::Registry;
use crate::{Effect::Action, Error::Common};

/// Creates an effect that, when executed, will request call hierarchy incoming
/// calls.
pub fn Fn(
	ItemDTO:Value,
) -> Action::Struct<Arc<dyn Registry::Trait>, Common::Enum, Option<Value>> {
	Action::Struct::New(Arc::new(move |Registry:Arc<dyn Registry::Trait>| {
		let ItemDTOClone = ItemDTO.clone();

		Box::pin(async move {
			Registry.ProvideCallHierarchyIncomingCalls(ItemDTOClone).await
		})
	}))
}
