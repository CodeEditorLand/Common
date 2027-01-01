//! # Workspace::RequestTrust: ask the user to trust the workspace
//!
//! ## Contract
//!
//! - `Fn(Options) -> Action::EffectActionRow<Arc<dyn
//!   Provider::WorkspaceProviderTrait>, Common::Enum, bool>`: builds an effect
//!   that calls `Provider::WorkspaceProviderTrait::RequestWorkSpaceTrust` with
//!   `Options` and resolves to whether trust was granted.
//! - `MUST` clone `Options` on every execution so the effect can be applied
//!   more than once (mechanism: `Options.clone()` inside the closure).
//!
//! ## Limits
//!
//! - Does not show the prompt itself: `Workspace::Provider` answers and returns
//!   its own error through `Common::Enum`.
//! - Does not parse `Options`: it is an opaque `Value` forwarded as-is.
//! - Does not execute the effect: the returned `Action::EffectActionRow` runs
//!   when the caller applies it with a provider.

/// Builds an effect that asks `Provider::WorkspaceProviderTrait` to prompt the
/// user to grant or deny trust to the current workspace.
///
/// # Parameters
/// * `Options`: An optional `serde_json::Value` that can contain additional
///   information or options for the trust prompt.
///
/// # Returns
/// An `Action::EffectActionRow` that resolves with a `bool` indicating whether
/// trust was granted.
pub fn Fn(
	Options: Option<Value>,
) -> Action::EffectActionRow<
	Arc<dyn Provider::WorkspaceProviderTrait>,
	Common::ErrorCommon,
	bool,
> {
	Action::EffectActionRow::New(Arc::new(
		move |Capability: Arc<dyn Provider::WorkspaceProviderTrait>| {
			let OptionsClone = Options.clone();

			Box::pin(async move {
				Capability.RequestWorkSpaceTrust(OptionsClone).await
			})
		},
	))
}

use std::sync::Arc;

use serde_json::Value;

use super::super::Queries::Provider;
use crate::{Effect::Action, Error::Common};
