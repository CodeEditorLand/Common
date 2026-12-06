//! # ProvideCallHierarchy Effect
//!
//! Defines the `Action::Struct` for requesting call hierarchy incoming calls from
//! a language feature provider.
//!
//! Exports: `Fn`.

use std::sync::Arc;

use serde_json::Value;

use super::Registry;
use crate::{
	Effect::Action,
	Error::Common,
};

/// Creates an effect that, when executed, will request call hierarchy incoming
/// calls.
pub fn Fn(
	ItemDTO:Value,
) -> Action::Struct<
	Arc<dyn Registry::Trait>,
	Common::Enum,
	Option<Value>,
> {
	Action::Struct::New(Arc::new(
		move |Registry:Arc<dyn Registry::Trait>| {
			let ItemDTOClone = ItemDTO.clone();

			Box::pin(async move {
				Registry.ProvideCallHierarchyIncomingCalls(ItemDTOClone).await
			})
		},
	))
}
