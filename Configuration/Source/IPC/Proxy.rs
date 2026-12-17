//! # IPC::Proxy: forward a call to another sidecar
//!
//! ## What this is
//!
//! Declarative `Action::Struct` that routes a call to a target sidecar without
//! understanding its content: extracts `Method` and optional `Parameters` from
//! `CallData` and forwards via `SendRequestToSideCar` with a 30000 ms timeout.
//!
//! ## What it refuses
//!
//! - A `CallData` without a string `Method`: `C!` returns an invalid-argument
//!   error naming `CallData.Method`; the provider returns its own errors.

use std::sync::Arc;

use serde_json::Value;

use super::Provider;
use crate::{Effect::Action, Error::Common};

/// Creates an effect that proxies an RPC call to a specified target sidecar.
///
/// # Parameters
///
/// * `TargetSideCarIdentifier`: The unique ID of the sidecar to which the call
///   should be proxied.
/// * `CallData`: A JSON `Value` expected to be an object containing `{"Method":
///   "...", "Parameters": ...}`.
///
/// # Returns
///
/// An `Action::Struct` that resolves with the JSON `Value` returned by the
/// target sidecar.
pub fn Fn(
	TargetSideCarIdentifier:String,

	CallData:Value,
) -> Action::Struct<Arc<dyn Provider::Trait>, Common::Enum, Value> {
	Action::Struct::New(Arc::new(move |Capability:Arc<dyn Provider::Trait>| {
		let TargetIdentifierClone = TargetSideCarIdentifier.clone();

		let CallDataClone = CallData.clone();

		Box::pin(async move {
			let MethodString = C!(
				CallDataClone
					|> Key("Method")
					|> Texted
					|> Require_Argument(
						"CallData.Method",

						"Expected a 'Method' string field in CallData for \
						 proxying."
					)
			)?
			.to_string();

			let ParametersValue =
				C!(CallDataClone |> Key("Parameters") |> Clone |> Null);

			// A default timeout here; a real implementation might make this
			// configurable by extracting it from the CallData payload.

			Capability
				.SendRequestToSideCar(
					TargetIdentifierClone,
					MethodString,
					ParametersValue,
					30000,
				)
				.await
		})
	}))
}
