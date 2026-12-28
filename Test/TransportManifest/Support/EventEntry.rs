//! # Common::Test::TransportManifest::Support::EventEntry: A valid host-to-client event row.

/// A valid host-to-client event row.
pub(crate) fn Fn() -> Entry {

	let mut Row = BaseEntry();

	Row.ID = "sky://configuration/changed".to_string();

	Row.Kind = Kind::Event;

	Row.Direction = Direction::HostToClient;

	Row.Wire = Wire::TauriEvents;

	Row.Shape = ShapeRef::New(
		"ConfigurationChanged",

		"sky://configuration/changed",

		ShapeSource::Common,
	);

	Row.EffectClaim = None;

	Row.Transports = vec![Wire::TauriEvents, Wire::gRPCNative];

	Row.Priority = Priority::Enum::Low;

	Row.Owner = Plane::RendererMain;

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
