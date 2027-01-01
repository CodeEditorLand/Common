//! # Workspace::ConfigurationPath: read the workspace file path
//!
//! ## Contract
//!
//! - `Fn() -> Action::EffectActionRow<Arc<dyn
//!   Provider::WorkspaceProviderTrait>, Common::Enum, Option<PathBuf>>`: builds
//!   an effect that calls
//!   `Provider::WorkspaceProviderTrait::GetWorkSpaceConfigurationPath` and
//!   resolves to the workspace configuration file's path, or `None` when none
//!   is open.
//!
//! ## Limits
//!
//! - Does not locate the file itself: `Workspace::Provider` answers and returns
//!   its own error through `Common::Enum`.
//! - Does not execute the effect: the returned `Action::EffectActionRow` runs
//!   when the caller applies it with a provider.

/// Builds an effect that reads the current workspace's configuration file path
/// (for example the `.code-workspace` file) through
/// `Provider::WorkspaceProviderTrait`.
///
/// # Returns
/// An `Action::EffectActionRow` that resolves with an `Option<PathBuf>`,
/// containing the path if a workspace configuration file is open, or `None`
/// otherwise.
pub fn Fn() -> Action::EffectActionRow<
	Arc<dyn Provider::WorkspaceProviderTrait>,
	Common::ErrorCommon,
	Option<PathBuf>,
> {
	Action::EffectActionRow::New(Arc::new(
		move |Capability: Arc<dyn Provider::WorkspaceProviderTrait>| {
			Box::pin(
				async move { Capability.GetWorkSpaceConfigurationPath().await },
			)
		},
	))
}

use std::{path::PathBuf, sync::Arc};

use super::Provider;
use crate::{Effect::Action, Error::Common};
