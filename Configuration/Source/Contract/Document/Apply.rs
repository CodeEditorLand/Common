//! # Document::Apply: apply text changes
//!
//! ## Contract
//!
//! - `Fn(URI: URL, NewVersionIdentifier: i64, ChangesDTOCollection: Value,
//!   IsDirtyAfterChange: bool, IsUndoing: bool, IsRedoing: bool) ->
//!   Action::EffectActionRow<Arc<dyn Provider::DocumentProviderTrait>,
//!   Common::Enum, ()>`: builds an effect that calls
//!   `Provider::DocumentProviderTrait::ApplyDocumentChanges` with all six
//!   arguments.
//! - `MUST` name the document version after the change: `NewVersionIdentifier`
//!   is a required parameter (mechanism: `Fn` signature and
//!   `ApplyDocumentChanges`).
//!
//! ## Limits
//!
//! - Does not validate the changes or the version;
//!   `Provider::DocumentProviderTrait` owns the document update.
//! - Propagates `Common::Enum` from `ApplyDocumentChanges` unchanged.

/// Creates an effect that, when executed, will apply a collection of content
/// changes to the document at the given URI. This is the primary mechanism
/// for handling edits originating from the extension host.
///
/// # Parameters
/// * `URI`: The `URL` of the document to modify.
/// * `NewVersionIdentifier`: The new version ID of the document after the
///   change is applied.
/// * `ChangesDTOCollection`: A DTO representing the set of text changes to
///   apply.
/// * `IsDirtyAfterChange`: A flag indicating the document's dirty state after
///   the change.
/// * `IsUndoing`: A flag indicating if this change is part of an "undo"
///   operation.
/// * `IsRedoing`: A flag indicating if this change is part of a "redo"
///   operation.
///
/// # Returns
/// An `Action::EffectActionRow` that resolves to `()` on success. The effect
/// propagates `Common::Enum` from `ApplyDocumentChanges`.
pub fn Fn(
	URI: Url,

	NewVersionIdentifier: i64,

	ChangesDTOCollection: Value,

	IsDirtyAfterChange: bool,

	IsUndoing: bool,

	IsRedoing: bool,
) -> Action::EffectActionRow<
	Arc<dyn Provider::DocumentProviderTrait>,
	Common::ErrorCommon,
	(),
> {
	Action::EffectActionRow::New(Arc::new(
		move |Capability: Arc<dyn Provider::DocumentProviderTrait>| {
			let URIClone = URI.clone();

			let ChangesClone = ChangesDTOCollection.clone();

			Box::pin(async move {
				Capability
					.ApplyDocumentChanges(
						URIClone,
						NewVersionIdentifier,
						ChangesClone,
						IsDirtyAfterChange,
						IsUndoing,
						IsRedoing,
					)
					.await
			})
		},
	))
}

use std::sync::Arc;

use serde_json::Value;
use url::Url;

use super::Provider;
use crate::{Effect::Action, Error::Common};
