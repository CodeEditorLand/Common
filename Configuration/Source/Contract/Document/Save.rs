//! # Document::Save: save one document
//!
//! ## Contract
//!
//! - `Fn(URI: URL) -> Action::EffectActionRow<Arc<dyn
//!   Provider::DocumentProviderTrait>, Common::Enum, bool>`: builds an effect
//!   that calls `Provider::DocumentProviderTrait::SaveDocument(URI)`.
//! - `MUST NOT` swallow a failure: the effect returns the provider's
//!   `Result<bool, Common::Enum>` unchanged (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not write the file or define what `false` means;
//!   `Provider::DocumentProviderTrait` owns the save.

/// Creates an effect that, when executed, will save the document at the
/// specified URI.
///
/// # Parameters
/// * `URI`: The `URL` of the document to save.
///
/// # Returns
/// An `Action::EffectActionRow` that resolves with a `bool` indicating whether
/// the save operation was successful, or `Common::Enum` from `SaveDocument` on
/// failure.
pub fn Fn(
	URI: Url,
) -> Action::EffectActionRow<
	Arc<dyn Provider::DocumentProviderTrait>,
	Common::ErrorCommon,
	bool,
> {
	Action::EffectActionRow::New(Arc::new(
		move |Capability: Arc<dyn Provider::DocumentProviderTrait>| {
			let URIClone = URI.clone();

			Box::pin(async move { Capability.SaveDocument(URIClone).await })
		},
	))
}

use std::sync::Arc;

use url::Url;

use super::Provider;
use crate::{Effect::Action, Error::Common};
