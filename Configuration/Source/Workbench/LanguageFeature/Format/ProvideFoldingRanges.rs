//! # LanguageFeature::ProvideFoldingRanges: request folding ranges
//!
//! ## Contract
//!
//! - `Fn(DocumentURI) -> Action::EffectActionRow<...>`: create an effect that
//!   requests folding ranges for `DocumentURI` from
//!   `Registry::ContractRegistryTrait`, resolving to `Option<Value>`.
//! - `MUST NOT` compute ranges locally; the effect forwards the URI to
//!   `Registry::ProvideFoldingRanges`.
//!
//! ## Limits
//!
//! - Nothing locally: `ProvideFoldingRanges` returns its own error through
//!   `Common::Enum`.

/// Creates an effect that, when executed, will request folding ranges.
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
				Registry.ProvideFoldingRanges(DocumentURIClone).await
			})
		},
	))
}

use std::sync::Arc;

use serde_json::Value;
use url::Url;

use crate::{Effect::Action, Error::Common, LanguageFeature::Registry};
