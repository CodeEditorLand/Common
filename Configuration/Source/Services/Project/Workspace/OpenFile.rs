//! # Workspace::OpenFile: open a file in an editor
//!
//! ## Contract
//!
//! - `Fn(Path) -> Action::EffectActionRow<Arc<dyn
//!   Provider::WorkspaceProviderTrait>, Common::Enum, ()>`: builds an effect
//!   that calls `Provider::WorkspaceProviderTrait::OpenFile` with `Path` and
//!   resolves to `()`.
//! - `MUST` clone `Path` on every execution so the effect can be applied more
//!   than once (mechanism: `Path.clone()` inside the closure).
//!
//! ## Limits
//!
//! - Does not open or reveal the file itself: `Workspace::Provider` answers and
//!   returns its own error through `Common::Enum`.
//! - Does not execute the effect: the returned `Action::EffectActionRow` runs
//!   when the caller applies it with a provider.

/// Builds an effect that asks `Provider::WorkspaceProviderTrait` to open a file
/// path in an editor.
///
/// # Parameters
/// * `Path`: The `PathBuf` of the file to open.
///
/// # Returns
/// An `Action::EffectActionRow` that resolves to `()` on success.
pub fn Fn(
	Path: PathBuf,
) -> Action::EffectActionRow<
	Arc<dyn Provider::WorkspaceProviderTrait>,
	Common::ErrorCommon,
	(),
> {
	Action::EffectActionRow::New(Arc::new(
		move |Capability: Arc<dyn Provider::WorkspaceProviderTrait>| {
			let PathClone = Path.clone();

			Box::pin(async move { Capability.OpenFile(PathClone).await })
		},
	))
}

use std::{path::PathBuf, sync::Arc};

use super::Provider;
use crate::{Effect::Action, Error::Common};
