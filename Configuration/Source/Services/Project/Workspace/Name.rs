//! # Workspace::Name: the workspace name
//!
//! ## Contract
//!
//! - `Fn() -> Action::EffectActionRow<Arc<dyn
//!   Provider::WorkspaceProviderTrait>, Common::Enum, Option<String>>`: builds
//!   an effect that calls `Provider::WorkspaceProviderTrait::GetWorkSpaceName`
//!   and resolves to the current workspace's display name, or `None` when it
//!   has none.
//!
//! ## Limits
//!
//! - Does not derive a name itself: `Workspace::Provider` answers and returns
//!   its own error through `Common::Enum`.
//! - Does not execute the effect: the returned `Action::EffectActionRow` runs
//!   when the caller applies it with a provider.

/// Builds an effect that retrieves the display name of the current workspace
/// through `Provider::WorkspaceProviderTrait`.
///
/// # Returns
/// An `Action::EffectActionRow` that resolves with an `Option<String>`
/// containing the workspace name.
pub fn Fn() -> Action::EffectActionRow<
	Arc<dyn Provider::WorkspaceProviderTrait>,
	Common::ErrorCommon,
	Option<String>,
> {
	Action::EffectActionRow::New(Arc::new(
		move |Capability: Arc<dyn Provider::WorkspaceProviderTrait>| {
			Box::pin(async move { Capability.GetWorkSpaceName().await })
		},
	))
}

use std::sync::Arc;

use super::Provider;
use crate::{Effect::Action, Error::Common};
