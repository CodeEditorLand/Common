//! # Common::Test::TransportManifest::Support::ChannelEntry: A valid channel-call row bound to the `configuration` channel.

/// A valid channel-call row bound to the `configuration` channel.
pub(crate) fn Fn() -> Entry {
	let mut Row = BaseEntry();

	Row.Body.ID = "channel:configuration:get".to_string();

	Row.Body.Kind = Kind::ChannelCall;

	Row.Body.ChannelID = Some(ChannelID::New("configuration"));

	Row.Body.Transports = vec![Wire::TauriChannel];

	Common::Transport::Manifest::Entry::Build_Entry_Row(
		Row.Body.ID.clone(),
		Row.Body,
	)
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
