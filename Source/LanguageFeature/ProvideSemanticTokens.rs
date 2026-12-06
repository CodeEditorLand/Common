//! # ProvideSemanticTokens Effect
//!
//! Defines the `Action::Struct` for requesting semantic tokens from a language
//! feature provider.
//!
//! Exports: `Fn`.

use std::sync::Arc;

use serde_json::Value;
use url::Url;

use super::Registry;
use crate::{
	Effect::Action,
	Error::Common,
};

/// Creates an effect that, when executed, will request semantic tokens.
pub fn Fn(
	DocumentURI:Url,
) -> Action::Struct<
	Arc<dyn Registry::Trait>,
	Common::Enum,
	Option<Value>,
> {
	Action::Struct::New(Arc::new(
		move |Registry:Arc<dyn Registry::Trait>| {
			let DocumentURIClone = DocumentURI.clone();

			Box::pin(async move {
				Registry.ProvideSemanticTokensFull(DocumentURIClone).await
			})
		},
	))
}
