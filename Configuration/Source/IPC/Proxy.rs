//! # IPC::Proxy: forward a call to another sidecar
//!
//! An `Action::Struct` that routes a call the host received from one process to
//! another without understanding its content. The payload carries its own
//! `Method` and optional `Parameters`.
//!
//! Exports: `Fn`.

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
			let MethodString = CallDataClone
				.get("Method")
				.and_then(Value::as_str)
				.ok_or_else(|| {
					Common::Enum::InvalidArgument {
						ArgumentName:"CallData.Method".to_string(),

						Reason:"Expected a 'Method' string field in CallData \
						        for proxying."
							.to_string(),
					}
				})?
				.to_string();

			let ParametersValue = (CallDataClone)
				.get("Parameters")
				.cloned()
				.unwrap_or(::serde_json::Value::Null);

			// A default timeout here; a real implementation might make this
			// configurable by extracting it from the CallData payload.
			let DefaultTimeoutMilliseconds = 30000;

			Capability
				.SendRequestToSideCar(
					TargetIdentifierClone,
					MethodString,
					ParametersValue,
					DefaultTimeoutMilliseconds,
				)
				.await
		})
	}))
}
