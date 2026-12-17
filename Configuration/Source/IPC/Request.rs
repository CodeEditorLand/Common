//! # IPC::Request: send a request and await the response
//!
//! ## What this is
//!
//! Declarative `Action::Struct` that sends an RPC call to a sidecar through
//! `IPC::Provider::Trait` and resolves with its reply, bounded by the caller's
//! timeout in milliseconds.
//!
//! ## What it refuses
//!
//! - Nothing locally: `SendRequestToSideCar` returns the provider's own error
//!   (including a timeout) through `Common::Enum`.

use std::sync::Arc;

use serde_json::Value;

use super::Provider;
use crate::{Effect::Action, Error::Common};

/// Creates an effect that, when executed, will send a request to a specified
/// sidecar process and await its response.
///
/// # Parameters
///
/// * `SideCarIdentifier`: The unique ID of the target sidecar process.
/// * `Method`: The name of the RPC method to be invoked on the sidecar.
/// * `Parameters`: A `serde_json::Value` containing the parameters for the
///   request.
/// * `TimeoutMilliseconds`: The maximum time to wait for a response before
///   failing.
///
/// # Returns
///
/// An `Action::Struct` that resolves with the `serde_json::Value` response from
/// the sidecar.
pub fn Fn(
	SideCarIdentifier:String,

	Method:String,

	Parameters:Value,

	TimeoutMilliseconds:u64,
) -> Action::Struct<Arc<dyn Provider::Trait>, Common::Enum, Value> {
	Action::Struct::New(Arc::new(move |Capability:Arc<dyn Provider::Trait>| {
		let SideCarIdentifierClone = SideCarIdentifier.clone();

		let MethodClone = Method.clone();

		let ParametersClone = Parameters.clone();

		Box::pin(async move {
			Capability
				.SendRequestToSideCar(
					SideCarIdentifierClone,
					MethodClone,
					ParametersClone,
					TimeoutMilliseconds,
				)
				.await
		})
	}))
}
