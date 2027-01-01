//! # IPC::Proxy: forward a call to another sidecar
//!
//! ## Contract
//!
//! - `Fn(TargetSideCarIdentifier: String, CallData: Value) ->
//!   Action::EffectActionRow<Arc<dyn Provider::IPCProviderTrait>, Common::Enum,
//!   Value>`: extracts a string `Method` and optional `Parameters` from
//!   `CallData` and calls `Provider::IPCProviderTrait::SendRequestToSideCar`
//!   with a 30000 ms timeout.
//! - `MUST` forward `Method` verbatim and default missing `Parameters` to
//!   `Value::Null` (mechanism: `C!` `Key`/`Null`).
//! - Refuses a `CallData` without a string `Method`: `C!` returns an
//!   invalid-argument error naming `CallData.Method` (mechanism: `C!`).
//!
//! ## Limits
//!
//! - Does not validate `Parameters` or make the 30000 ms timeout configurable;
//!   `Provider::IPCProviderTrait` owns the call and its error.

/// Builds an effect that proxies an RPC call to `TargetSideCarIdentifier`
/// through `Provider::IPCProviderTrait::SendRequestToSideCar`.
///
/// # Errors
///
/// The returned effect resolves to `Common::Enum` when `CallData` has no
/// string `Method` or when `Provider::IPCProviderTrait::SendRequestToSideCar`
/// fails.
pub fn Fn(
	TargetSideCarIdentifier: String,

	CallData: Value,
) -> Action::EffectActionRow<
	Arc<dyn Provider::IPCProviderTrait>,
	Common::ErrorCommon,
	Value,
> {
	Action::EffectActionRow::New(Arc::new(
		move |Capability: Arc<dyn Provider::IPCProviderTrait>| {
			let TargetIdentifierClone = TargetSideCarIdentifier.clone();

			let CallDataClone = CallData.clone();

			Box::pin(async move {
				// Fixed 30000 ms timeout; CallData carries no timeout field.

				Capability
					.SendRequestToSideCar(
						TargetIdentifierClone,
						C!(
							CallDataClone
								|> Key("Method")
								|> Texted
								|> Require_Argument(
									"CallData.Method",

									"Expected a 'Method' string field in CallData for \
									 proxying."
								)
						)?
						.to_string(),
						C!(CallDataClone |> Key("Parameters") |> Clone |> Null),
						30000,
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
