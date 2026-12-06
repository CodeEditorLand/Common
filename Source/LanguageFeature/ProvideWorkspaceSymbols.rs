//! # ProvideWorkspaceSymbols Effect
//!
//! Defines the `Action::Struct` for requesting workspace symbols from a language
//! feature provider.
//!
//! Exports: `Fn`.

use std::sync::Arc;

use serde_json::Value;

use super::Registry;
use crate::{
	Effect::Action,
	Error::Common,
};

/// Creates an effect that, when executed, will request workspace symbols.
pub fn Fn(
	Query:String,
) -> Action::Struct<
	Arc<dyn Registry::Trait>,
	Common::Enum,
	Option<Value>,
> {
	Action::Struct::New(Arc::new(
		move |Registry:Arc<dyn Registry::Trait>| {
			let QueryClone = Query.clone();

			Box::pin(async move {
				Registry.ProvideWorkspaceSymbols(QueryClone).await
			})
		},
	))
}
