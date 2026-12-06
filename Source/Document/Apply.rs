//! # Document::Apply: apply text changes
//!
//! ## What this is
//!
//! An `Action::Struct` that, when executed, applies a collection of text content
//! changes to the document at a given URI.
//!
//! ## Why it exists
//!
//! Every keystroke the extension host reports arrives as a change set. One
//! effect carries it with its version and dirty/undo/redo flags, so the host
//! can keep the document consistent.
//!
//! ## What it refuses
//!
//! - A versionless edit: every change carries `NewVersionIdentifier`.
//!
//! Exports: `Fn`.

use std::sync::Arc;

use serde_json::Value;
use url::Url;

use super::Provider;
use crate::{
	Effect::Action,
	Error::Common,
};

/// Creates an effect that, when executed, will apply a collection of content
/// changes to the document at the given URI. This is the primary mechanism
/// for handling edits originating from the extension host.
///
/// # Parameters
/// * `URI`: The `Url` of the document to modify.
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
/// An `Action::Struct` that resolves to `()` on success.
pub fn Fn(
	URI:Url,

	NewVersionIdentifier:i64,

	ChangesDTOCollection:Value,

	IsDirtyAfterChange:bool,

	IsUndoing:bool,

	IsRedoing:bool,
) -> Action::Struct<Arc<dyn Provider::Trait>, Common::Enum, ()> {
	Action::Struct::New(Arc::new(move |Capability:Arc<dyn Provider::Trait>| {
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
	}))
}
