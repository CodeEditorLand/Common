//! # IPC::Notify: send a fire-and-forget notification
//!
//! ## What this is
//!
//! Declarative `Action::Struct` that sends a notification to a sidecar through
//! `IPC::Provider::Trait` and resolves once the send completes, without
//! awaiting a response.
//!
//! ## What it refuses
//!
//! - Nothing locally: `SendNotificationToSideCar` returns the provider's own
//!   error through `Common::Enum`.

use std::sync::Arc;

use serde_json::Value;

use super::Provider;
use crate::{Effect::Action, Error::Common};

/// Creates an effect that, when executed, will send a fire-and-forget
/// notification to a specified sidecar process.
///
/// # Parameters
///
/// * `SideCarIdentifier`: The unique ID of the target sidecar process.
/// * `Method`: The name of the notification method to be invoked on the
///   sidecar.
/// * `Parameters`: A `serde_json::Value` containing the parameters for the
///   notification.
///
/// # Returns
///
/// An `Action::Struct` that resolves to `()` on success.
pub fn Fn(
	SideCarIdentifier:String,

	Method:String,

	Parameters:Value,
) -> Action::Struct<Arc<dyn Provider::Trait>, Common::Enum, ()> {
	Action::Struct::New(Arc::new(move |Capability:Arc<dyn Provider::Trait>| {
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
	}))
}
