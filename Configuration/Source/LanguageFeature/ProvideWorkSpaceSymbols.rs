//! # ProvideWorkSpaceSymbols Effect
//!
//! ## What this is
//!
//! Declarative `Action::Struct` that requests workspace symbols for a query
//! from the `Registry::Trait` capability.
//!
//! ## What it refuses
//!
//! - Nothing locally: `Registry.ProvideWorkSpaceSymbols` returns its own error
//!   through `Common::Enum`.

use std::sync::Arc;

use serde_json::Value;

use super::Registry;
use crate::{Effect::Action, Error::Common};

/// Creates an effect that, when executed, will request workspace symbols.
pub fn Fn(
	Query:String,
) -> Action::Struct<Arc<dyn Registry::Trait>, Common::Enum, Option<Value>> {
	Action::Struct::New(Arc::new(move |Registry:Arc<dyn Registry::Trait>| {
		let QueryClone = Query.clone();

		Box::pin(
			async move { Registry.ProvideWorkSpaceSymbols(QueryClone).await },
		)
	}))
}
