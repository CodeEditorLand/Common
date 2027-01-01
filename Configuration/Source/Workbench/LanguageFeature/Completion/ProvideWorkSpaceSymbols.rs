//! # LanguageFeature::ProvideWorkSpaceSymbols: request workspace symbols
//!
//! ## Contract
//!
//! - `Fn(Query) -> Action::EffectActionRow<...>`: create an effect that
//!   requests the workspace symbols matching `Query` from
//!   `Registry::ContractRegistryTrait`, resolving to `Option<Value>`.
//! - `MUST NOT` filter symbols locally; the effect forwards `Query` to
//!   `Registry::ProvideWorkSpaceSymbols`.
//!
//! ## Limits
//!
//! - Nothing locally: `Registry.ProvideWorkSpaceSymbols` returns its own error
//!   through `Common::Enum`.

/// Creates an effect that, when executed, will request workspace symbols.
pub fn Fn(
	Query: String,
) -> Action::EffectActionRow<
	Arc<dyn Registry::ContractRegistryTrait>,
	Common::ErrorCommon,
	Option<Value>,
> {
	Action::EffectActionRow::New(Arc::new(
		move |Registry: Arc<dyn Registry::ContractRegistryTrait>| {
			let QueryClone = Query.clone();

			Box::pin(async move {
				Registry.ProvideWorkSpaceSymbols(QueryClone).await
			})
		},
	))
}

use std::sync::Arc;

use serde_json::Value;

use crate::{Effect::Action, Error::Common, LanguageFeature::Registry};
