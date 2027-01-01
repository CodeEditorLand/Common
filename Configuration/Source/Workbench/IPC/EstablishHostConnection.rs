//! # IPC::EstablishHostConnection: confirm a sidecar is reachable
//!
//! ## Contract
//!
//! - `Fn(SideCarIdentifier: String) -> Action::EffectActionRow<Arc<dyn
//!   Provider::IPCProviderTrait>, Common::Enum, ()>`: wraps `Notify::Fn` with
//!   `"$InitialHandshake"` and `Value::Null`.
//! - `MUST NOT` await a response: the handshake is a notification (mechanism:
//!   `Notify::Fn` calls `SendNotificationToSideCar`).
//!
//! ## Limits
//!
//! - Does not confirm the sidecar is listening or return a reply; the
//!   provider's notification result is the only signal.

/// Builds an effect that sends the `$InitialHandshake` notification to
/// `SideCarIdentifier` through `Notify::Fn`.
///
/// # Errors
///
/// The returned effect resolves to `Common::Enum` when
/// `Provider::IPCProviderTrait::SendNotificationToSideCar` fails.
pub fn Fn(
	SideCarIdentifier: String,
) -> Action::EffectActionRow<
	Arc<dyn Provider::IPCProviderTrait>,
	Common::ErrorCommon,
	(),
> {
	Notify::Fn(SideCarIdentifier, "$InitialHandshake".to_string(), Value::Null)
}

use std::sync::Arc;

use serde_json::Value;

use super::{Notify, Provider};
use crate::{Effect::Action, Error::Common};
