//! # IPC::Request: send a request and await the response
//!
//! ## Contract
//!
//! - `Fn(SideCarIdentifier: String, Method: String, Parameters: Value,
//!   TimeoutMilliseconds: u64) -> Action::EffectActionRow<Arc<dyn
//!   Provider::IPCProviderTrait>, Common::Enum, Value>`: builds an effect that
//!   calls `Provider::IPCProviderTrait::SendRequestToSideCar`.
//! - `MUST NOT` swallow a failure: the effect returns the provider's
//!   `Result<Value, Common::Enum>` unchanged (mechanism: `Result`).
//! - `MUST` bound the await by `TimeoutMilliseconds` when it is non-zero: on
//!   elapsed the effect returns `Common::Enum::IPCError` naming the sidecar and
//!   the millis; `0` awaits without a bound.
//!
//! ## Limits
//!
//! - The provider also receives `TimeoutMilliseconds`; whichever deadline fires
//!   first wins, and both map to `Common::Enum::IPCError`.

/// Builds an effect that sends a request to `SideCarIdentifier` and resolves
/// with the response through `Provider::IPCProviderTrait`.
///
/// # Errors
///
/// The returned effect resolves to `Common::Enum` when
/// `Provider::IPCProviderTrait::SendRequestToSideCar` fails, including on
/// timeout.
pub fn Fn(
	SideCarIdentifier: String,

	Method: String,

	Parameters: Value,

	TimeoutMilliseconds: u64,
) -> Action::EffectActionRow<
	Arc<dyn Provider::IPCProviderTrait>,
	Common::ErrorCommon,
	Value,
> {
	Action::EffectActionRow::New(Arc::new(
		move |Capability: Arc<dyn Provider::IPCProviderTrait>| {
			let SideCarIdentifierClone = SideCarIdentifier.clone();

			let MethodClone = Method.clone();

			let ParametersClone = Parameters.clone();

			let SideCarLabel = SideCarIdentifier.clone();

			Box::pin(async move {
				let Call = Capability.SendRequestToSideCar(
					SideCarIdentifierClone,
					MethodClone,
					ParametersClone,
					TimeoutMilliseconds,
				);

				if TimeoutMilliseconds == 0 {
					return Call.await;
				}

				match tokio::time::timeout(
					std::time::Duration::from_millis(TimeoutMilliseconds),
					Call,
				)
				.await
				{
					Ok(Outcome) => Outcome,

					Err(_) => {
						Err(Common::ErrorCommon::IPCError {
							Description: format!(
								"request to {} timed out after {} ms",
								SideCarLabel, TimeoutMilliseconds
							),
						})
					},
				}
			})
		},
	))
}

use std::sync::Arc;

use serde_json::Value;

use super::Provider;
use crate::{Effect::Action, Error::Common};
