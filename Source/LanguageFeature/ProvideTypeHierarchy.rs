//! # ProvideTypeHierarchy Effect
//!
//! Defines the `Action::Struct` for requesting type hierarchy supertypes from a
//! language feature provider.
//!
//! Exports: `Fn`.

use std::sync::Arc;

use serde_json::Value;

use super::Registry;
use crate::{
	Effect::Action,
	Error::Common,
};

/// Creates an effect that, when executed, will request type hierarchy
/// supertypes.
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
				Registry.ProvideTypeHierarchySupertypes(ItemDTOClone).await
			})
		},
	))
}
