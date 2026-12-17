//! # IPC::EstablishHostConnection: confirm a sidecar is reachable
//!
//! ## What this is
//!
//! A convenience action wrapping `IPC::Notify::Fn` with the standard
//! `$InitialHandshake` notification and null payload, so a caller can confirm
//! connectivity in one call.
//!
//! ## What it refuses
//!
//! - Nothing locally: the wrapped `Notify` effect returns the provider's own
//!   error through `Common::Enum`.

use std::sync::Arc;

use serde_json::Value;

use super::{Notify, Provider};
use crate::{Effect::Action, Error::Common};

/// Creates a convenience effect that can be used to perform an initial
/// handshake or ping a sidecar process to confirm connectivity.
///
/// A specialized wrapper around `Notify::Fn`, pre-filling the method name and
/// parameters for a standard handshake notification.
///
/// # Parameters
///
/// * `SideCarIdentifier`: The unique ID of the sidecar process to connect to.
///
/// # Returns
///
/// An action that resolves to `()` on success and requires the `Provider`
/// capability to be executed.
pub fn Fn(
	SideCarIdentifier:String,
) -> Action::Struct<Arc<dyn Provider::Trait>, Common::Enum, ()> {
	Notify::Fn(SideCarIdentifier, "$InitialHandshake".to_string(), Value::Null)
}
