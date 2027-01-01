//! # IPC::Notify: send a fire-and-forget notification
//!
//! ## Contract
//!
//! - `Fn(SideCarIdentifier: String, Method: String, Parameters: Value) ->
//!   Action::EffectActionRow<Arc<dyn Provider::IPCProviderTrait>, Common::Enum,
//!   ()>`: builds an effect that calls
//!   `Provider::IPCProviderTrait::SendNotificationToSideCar`.
//! - `MUST NOT` await a response: resolves once the send completes (mechanism:
//!   `SendNotificationToSideCar` returns `Result<(), _>`).
//!
//! ## Limits
//!
//! - Does not serialize, retry or interpret `Parameters`;
//!   `Provider::IPCProviderTrait` owns delivery and the error.

/// Builds an effect that sends a fire-and-forget notification to
/// `SideCarIdentifier` through `Provider::IPCProviderTrait`.
///
/// # Errors
///
/// The returned effect resolves to `Common::Enum` when
/// `Provider::IPCProviderTrait::SendNotificationToSideCar` fails.
pub fn Fn(
	SideCarIdentifier: String,

	Method: String,

	Parameters: Value,
) -> Action::EffectActionRow<
	Arc<dyn Provider::IPCProviderTrait>,
	Common::ErrorCommon,
	(),
> {
	Action::EffectActionRow::New(Arc::new(
		move |Capability: Arc<dyn Provider::IPCProviderTrait>| {
			let SideCarIdentifierClone = SideCarIdentifier.clone();

			let MethodClone = Method.clone();

			let ParametersClone = Parameters.clone();

			Box::pin(async move {
				Capability
					.SendNotificationToSideCar(
						SideCarIdentifierClone,
						MethodClone,
						ParametersClone,
					)
					.await
			})
		},
	))
}

use std::sync::Arc;

use serde_json::Value;

use super::Provider;
use crate::{Effect::Action, Error::Common};
