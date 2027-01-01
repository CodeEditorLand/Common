//! # Common::Test::TransportManifest::Support::EventEntry: A valid host-to-client event row.

/// A valid host-to-client event row.
pub(crate) fn Fn() -> Entry {
	let mut Row = BaseEntry();

	Row.Body.ID = "sky://configuration/changed".to_string();

	Row.Body.Kind = Kind::Event;

	Row.Body.Direction = Direction::HostToClient;

	Row.Body.Wire = Wire::TauriEvents;

	Row.Body.Shape = ShapeRef::New(
		"ConfigurationChanged",
		"sky://configuration/changed",
		ShapeSource::Common,
	);

	Row.Body.EffectClaim = None;

	Row.Body.Transports = vec![Wire::TauriEvents, Wire::gRPCNative];

	Row.Body.Priority = Priority::ChannelPriorityEnum::Low;

	Row.Body.Owner = Plane::RendererMain;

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
