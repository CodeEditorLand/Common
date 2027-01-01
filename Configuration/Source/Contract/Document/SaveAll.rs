//! # Document::SaveAll: save every dirty document
//!
//! ## Contract
//!
//! - `Fn(IncludeUntitled: bool) -> Action::EffectActionRow<Arc<dyn
//!   Provider::DocumentProviderTrait>, Common::Enum, Vec<bool>>`: builds an
//!   effect that calls
//!   `Provider::DocumentProviderTrait::SaveAllDocuments(IncludeUntitled)`.
//! - `MUST` report one outcome per document: the effect returns the provider's
//!   `Vec<bool>` unchanged (mechanism: `Vec<bool>` return type).
//!
//! ## Limits
//!
//! - Does not walk the open set, open dialogs or guarantee the result order or
//!   count; `Provider::DocumentProviderTrait` owns them.
//! - Propagates `Common::Enum` from `SaveAllDocuments` unchanged.

/// Creates an effect that, when executed, will save all documents that have
/// unsaved changes.
///
/// # Parameters
/// * `IncludeUntitled`: If `true`, the operation will also attempt to save
///   untitled documents. This will typically trigger a "Save As..." dialog (via
///   `UserInterface::Provider::DocumentProviderTrait`) for each untitled
///   document.
///
/// # Returns
/// An `Action::EffectActionRow` that resolves with a `Vec<bool>`, where each
/// boolean corresponds to the success of saving a particular document. The
/// effect propagates `Common::Enum` from `SaveAllDocuments`.
pub fn Fn(
	IncludeUntitled: bool,
) -> Action::EffectActionRow<
	Arc<dyn Provider::DocumentProviderTrait>,
	Common::ErrorCommon,
	Vec<bool>,
> {
	Action::EffectActionRow::New(Arc::new(
		move |Capability: Arc<dyn Provider::DocumentProviderTrait>| {
			Box::pin(async move {
				Capability.SaveAllDocuments(IncludeUntitled).await
			})
		},
	))
}

use std::sync::Arc;

use super::Provider;
use crate::{Effect::Action, Error::Common};
