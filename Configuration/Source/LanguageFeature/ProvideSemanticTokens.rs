//! # ProvideSemanticTokens Effect
//!
//! ## What this is
//!
//! Declarative `Action::Struct` that requests full semantic tokens for a
//! document URI from the `Registry::Trait` capability.
//!
//! ## What it refuses
//!
//! - Nothing locally: `ProvideSemanticTokensFull` returns its own error through
//!   `Common::Enum`.

use std::sync::Arc;

use serde_json::Value;
use url::Url;

use super::Registry;
use crate::{Effect::Action, Error::Common};

/// Creates an effect that, when executed, will request semantic tokens.
pub fn Fn(
	DocumentURI:Url,
) -> Action::Struct<Arc<dyn Registry::Trait>, Common::Enum, Option<Value>> {
	Action::Struct::New(Arc::new(move |Registry:Arc<dyn Registry::Trait>| {
		let DocumentURIClone = DocumentURI.clone();

		Box::pin(async move {
			Registry.ProvideSemanticTokensFull(DocumentURIClone).await
		})
	}))
}
