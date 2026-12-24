//! # LanguageFeature::ProvideTypeHierarchy: request type-hierarchy supertypes
//!
//! ## Contract
//!
//! - `Fn(ItemDTO) -> Action::Struct<...>`: create an effect that requests the
//!   type-hierarchy supertypes of `ItemDTO` from `Registry::Trait`, resolving
//!   to `Option<Value>`.
//! - `MUST NOT` inspect the item locally; the effect forwards `ItemDTO` to
//!   `Registry::ProvideTypeHierarchySupertypes`.
//!
//! ## Limits
//!
//! - Nothing locally: `ProvideTypeHierarchySupertypes` returns its own error
//!   through `Common::Enum`.

use std::sync::Arc;

use serde_json::Value;

use crate::LanguageFeature::Registry;
use crate::{Effect::Action, Error::Common};

/// Creates an effect that, when executed, will request type hierarchy
/// supertypes.
pub fn Fn(
	ItemDTO:Value,
) -> Action::Struct<Arc<dyn Registry::Trait>, Common::Enum, Option<Value>> {
	Action::Struct::New(Arc::new(move |Registry:Arc<dyn Registry::Trait>| {
		let ItemDTOClone = ItemDTO.clone();

		Box::pin(async move {
			Registry.ProvideTypeHierarchySupertypes(ItemDTOClone).await
		})
	}))
}
