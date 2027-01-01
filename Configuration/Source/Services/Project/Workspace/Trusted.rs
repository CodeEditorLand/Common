//! # Workspace::Trusted: the workspace trust-check effect
//!
//! ## Contract
//!
//! - `Fn() -> Action::EffectActionRow<Arc<dyn
//!   Provider::WorkspaceProviderTrait>, Common::Enum, bool>`: builds an effect
//!   that calls `Provider::WorkspaceProviderTrait::IsWorkSpaceTrusted` and
//!   resolves to the provider's trust answer.
//! - `MUST` return the provider's `Result` unchanged: the closure awaits
//!   `IsWorkSpaceTrusted()` and returns it without mapping (mechanism: direct
//!   `await` in the closure).
//! - Refuses a failed trust query when `IsWorkSpaceTrusted()` returns
//!   `Err(Common::Enum)`; the error is propagated as `Common::Enum` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not define or persist workspace trust: the provider owns the trust
//!   state, and `Workspace::RequestTrust` owns prompting.
//! - Does not enforce the security gate: it only reports the provider's answer;
//!   callers decide what to restrict.
//! - Does not cache the answer: each `Apply` calls `IsWorkSpaceTrusted()`
//!   again.

/// Builds the effect that asks the workspace provider whether the current
/// workspace is trusted.
///
/// The returned `Action::EffectActionRow` resolves to the provider's `bool`
/// answer when applied with a `Workspace::Provider::WorkspaceProviderTrait`
/// capability; a provider failure is returned as `Common::Enum`.
pub fn Fn() -> Action::EffectActionRow<
	Arc<dyn Provider::WorkspaceProviderTrait>,
	Common::ErrorCommon,
	bool,
> {
	Action::EffectActionRow::New(Arc::new(
		move |Capability: Arc<dyn Provider::WorkspaceProviderTrait>| {
			Box::pin(async move { Capability.IsWorkSpaceTrusted().await })
		},
	))
}

use std::sync::Arc;

use super::super::Queries::Provider;
use crate::{Effect::Action, Error::Common};
