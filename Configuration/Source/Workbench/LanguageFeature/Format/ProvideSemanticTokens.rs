//! # LanguageFeature::ProvideSemanticTokens: request full semantic tokens
//!
//! ## Contract
//!
//! - `Fn(DocumentURI) -> Action::EffectActionRow<...>`: create an effect that
//!   requests full semantic tokens for `DocumentURI` from
//!   `Registry::ContractRegistryTrait`, resolving to `Option<Value>`.
//! - `MUST NOT` compute tokens locally; the effect forwards `DocumentURI` to
//!   `Registry::ProvideSemanticTokensFull`.
//!
//! ## Limits
//!
//! - Nothing locally: `ProvideSemanticTokensFull` returns its own error through
//!   `Common::Enum`.

/// Creates an effect that, when executed, will request semantic tokens.
pub fn Fn(
	DocumentURI: Url,
) -> Action::EffectActionRow<
	Arc<dyn Registry::ContractRegistryTrait>,
	Common::ErrorCommon,
	Option<Value>,
> {
	Action::EffectActionRow::New(Arc::new(
		move |Registry: Arc<dyn Registry::ContractRegistryTrait>| {
			let DocumentURIClone = DocumentURI.clone();

			Box::pin(async move {
				Registry.ProvideSemanticTokensFull(DocumentURIClone).await
			})
		},
	))
}

use std::sync::Arc;

use serde_json::Value;
use url::Url;

use crate::{Effect::Action, Error::Common, LanguageFeature::Registry};
