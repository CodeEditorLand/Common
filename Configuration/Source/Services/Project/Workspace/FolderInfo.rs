//! # Workspace::FolderInfo: the folder containing a URI
//!
//! ## Contract
//!
//! - `Fn(URIToMatch) -> Action::EffectActionRow<Arc<dyn
//!   Provider::WorkspaceProviderTrait>, Common::Enum, Option<(URL, String,
//!   usize)>>`: builds an effect that calls
//!   `Provider::WorkspaceProviderTrait::GetWorkSpaceFolderInfo` and resolves to
//!   the folder's URL, name and index, or `None` when no open folder contains
//!   the URI.
//! - `MUST` clone `URIToMatch` on every execution so the effect can be applied
//!   more than once (mechanism: `URIToMatch.clone()` inside the closure).
//!
//! ## Limits
//!
//! - Does not test containment itself: `Workspace::Provider` answers and
//!   returns its own error through `Common::Enum`.
//! - Does not execute the effect: the returned `Action::EffectActionRow` runs
//!   when the caller applies it with a provider.

/// Builds an effect that asks `Provider::WorkspaceProviderTrait` which open
/// workspace folder contains the given URI.
///
/// Useful for determining which folder-level settings apply to a specific
/// file.
///
/// # Parameters
/// * `URIToMatch`: The `URL` of the resource (e.g., a file) for which to find
///   the containing workspace folder.
///
/// # Returns
/// An `Action::EffectActionRow` that resolves with an `Option` containing a
/// tuple of the folder's `URL`, name, and index, or `None` if the URI is not
/// within any open workspace folder.
pub fn Fn(
	URIToMatch: Url,
) -> Action::EffectActionRow<
	Arc<dyn Provider::WorkspaceProviderTrait>,
	Common::ErrorCommon,
	Option<(Url, String, usize)>,
> {
	Action::EffectActionRow::New(Arc::new(
		move |Capability: Arc<dyn Provider::WorkspaceProviderTrait>| {
			let URIClone = URIToMatch.clone();

			Box::pin(async move {
				Capability.GetWorkSpaceFolderInfo(URIClone).await
			})
		},
	))
}

use std::sync::Arc;

use url::Url;

use super::Provider;
use crate::{Effect::Action, Error::Common};
