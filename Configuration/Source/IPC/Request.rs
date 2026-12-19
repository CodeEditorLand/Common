//! # IPC::Request: send a request and await the response
//!
//! ## Contract
//!
//! - `Fn(SideCarIdentifier: String, Method: String, Parameters: Value,
//!   TimeoutMilliseconds: u64) -> Action::Struct<Arc<dyn Provider::Trait>,
//!   Common::Enum, Value>`: builds an effect that calls
//!   `Provider::Trait::SendRequestToSideCar`.
//! - `MUST NOT` swallow a failure: the effect returns the provider's
//!   `Result<Value, Common::Enum>` unchanged (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not enforce `TimeoutMilliseconds` or interpret the reply;
//!   `Provider::Trait` owns both.

use std::sync::Arc;

use serde_json::Value;

use super::Provider;
use crate::{Effect::Action, Error::Common};

/// Builds an effect that sends a request to `SideCarIdentifier` and resolves
/// with the response through `Provider::Trait`.
///
/// # Errors
///
/// The returned effect resolves to `Common::Enum` when
/// `Provider::Trait::SendRequestToSideCar` fails, including on timeout.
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
