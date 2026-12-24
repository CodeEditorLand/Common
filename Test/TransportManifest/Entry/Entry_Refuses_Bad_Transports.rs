//! # Common::Test::TransportManifest::Entry::Entry_Refuses_Bad_Transports: The primary wire and the transports list must agree.

/// The primary wire and the transports list must agree.
#[test]
fn Fn() {
	let mut Row = BaseEntry();

	Row.Transports = Vec::new();

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.Transports = vec![Wire::TauriIPC, Wire::GrpcNative];

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.Transports = vec![Wire::TauriChannel, Wire::TauriChannel];

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.Transports = vec![Wire::TauriChannel, Wire::None];

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.Wire = Wire::None;

	assert!(Row.Validate().is_err());

	Row.Transports = Vec::new();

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
				ChannelId,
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

use super::super::Support::BaseChannel::Fn as BaseChannel;
use super::super::Support::BaseEntry::Fn as BaseEntry;
use super::super::Support::ChannelEntry::Fn as ChannelEntry;
use super::super::Support::EventEntry::Fn as EventEntry;
