//! # Common::Test::TransportManifest::Entry::Entry_Refuses_Bad_Transports: The primary wire and the transports list must agree.

/// The primary wire and the transports list must agree.
#[test]
fn Fn() {

	let mut Row = BaseEntry();

	Row.Body.Transports = Vec::new();

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.Body.Transports = vec![Wire::TauriIPC, Wire::gRPCNative];

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.Body.Transports = vec![Wire::TauriChannel, Wire::TauriChannel];

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.Body.Transports = vec![Wire::TauriChannel, Wire::None];

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.Body.Wire = Wire::None;

	assert!(Row.Validate().is_err());

	Row.Body.Transports = Vec::new();

	assert!(Row.Validate().is_ok());
}

use Common::{
	IPC::Channel::Priority,
	Transport::{
		Manifest::{
			Entry::{
				Backpressure,
				BackpressureMode,
				Cancellation,
				Channel,
				ChannelID,
				ChannelKind,
				Direction,
				EffectClaimRef,
				Entry,
				HandlerRef,
				Kind,
				Plane,
				PriorityFromName,
				PriorityName,
				ProxyRef,
				Reconnect,
				ShapeRef,
				ShapeSource,
				Wire,
			},
			Lookup::{self, Catalog},
			Validate,
		},
		Type,
	},
};

use super::super::Support::{
	BaseChannel::Fn as BaseChannel,
	BaseEntry::Fn as BaseEntry,
	ChannelEntry::Fn as ChannelEntry,
	EventEntry::Fn as EventEntry,
};
