//! # Workspace::FoldersInfo: every open workspace folder
//!
//! ## Contract
//!
//! - `Fn() -> Action::EffectActionRow<Arc<dyn
//!   Provider::WorkspaceProviderTrait>, Common::Enum, Vec<(URL, String,
//!   usize)>>`: builds an effect that calls
//!   `Provider::WorkspaceProviderTrait::GetWorkSpaceFoldersInfo` and resolves
//!   to each open folder's URL, name and zero-based index.
//!
//! ## Limits
//!
//! - Does not enumerate the folders itself: `Workspace::Provider` answers and
//!   returns its own error through `Common::Enum`.
//! - Does not execute the effect: the returned `Action::EffectActionRow` runs
//!   when the caller applies it with a provider.

/// Builds an effect that retrieves every open workspace folder through
/// `Provider::WorkspaceProviderTrait`.
///
/// # Returns
/// An `Action::EffectActionRow` that resolves with a `Vec` of tuples, where
/// each tuple contains the folder's `URL`, its name as a `String`, and its
/// zero-based index.
pub fn Fn() -> Action::EffectActionRow<
	Arc<dyn Provider::WorkspaceProviderTrait>,
	Common::ErrorCommon,
	Vec<(Url, String, usize)>,
> {
	Action::EffectActionRow::New(Arc::new(
		move |Capability: Arc<dyn Provider::WorkspaceProviderTrait>| {
			Box::pin(async move { Capability.GetWorkSpaceFoldersInfo().await })
		},
	))
}

use std::sync::Arc;

use url::Url;

use super::Provider;
use crate::{Effect::Action, Error::Common};
