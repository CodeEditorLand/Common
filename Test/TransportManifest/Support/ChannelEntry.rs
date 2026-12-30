//! # Common::Test::TransportManifest::Support::ChannelEntry: A valid channel-call row bound to the `configuration` channel.

/// A valid channel-call row bound to the `configuration` channel.
pub(crate) fn Fn() -> Entry {

	let mut Row = BaseEntry();

	Row.ID = "channel:configuration:get".to_string();

	Row.Kind = Kind::ChannelCall;

	Row.ChannelID = Some(ChannelID::New("configuration"));

	Row.Transports = vec![Wire::TauriChannel];

	Row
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

use super::BaseEntry::Fn as BaseEntry;
