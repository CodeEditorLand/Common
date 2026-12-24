//! # LanguageFeature::ProvideWorkSpaceSymbols: request workspace symbols
//!
//! ## Contract
//!
//! - `Fn(Query) -> Action::Struct<...>`: create an effect that requests the
//!   workspace symbols matching `Query` from `Registry::Trait`, resolving to
//!   `Option<Value>`.
//! - `MUST NOT` filter symbols locally; the effect forwards `Query` to
//!   `Registry::ProvideWorkSpaceSymbols`.
//!
//! ## Limits
//!
//! - Nothing locally: `Registry.ProvideWorkSpaceSymbols` returns its own error
//!   through `Common::Enum`.

use std::sync::Arc;

use serde_json::Value;

use crate::LanguageFeature::Registry;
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
