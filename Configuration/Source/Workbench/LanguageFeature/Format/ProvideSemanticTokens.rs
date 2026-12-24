//! # LanguageFeature::ProvideSemanticTokens: request full semantic tokens
//!
//! ## Contract
//!
//! - `Fn(DocumentURI) -> Action::Struct<...>`: create an effect that requests
//!   full semantic tokens for `DocumentURI` from `Registry::Trait`, resolving
//!   to `Option<Value>`.
//! - `MUST NOT` compute tokens locally; the effect forwards `DocumentURI` to
//!   `Registry::ProvideSemanticTokensFull`.
//!
//! ## Limits
//!
//! - Nothing locally: `ProvideSemanticTokensFull` returns its own error through
//!   `Common::Enum`.

use std::sync::Arc;

use serde_json::Value;
use url::Url;

use crate::LanguageFeature::Registry;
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
