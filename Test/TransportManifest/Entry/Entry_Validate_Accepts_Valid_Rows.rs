//! # Common::Test::TransportManifest::Entry::Entry_Validate_Accepts_Valid_Rows: A valid request, channel-call and event row all validate.

/// A valid request, channel-call and event row all validate.
#[test]
fn Fn() {

	assert!(BaseEntry().Validate().is_ok());

	assert!(ChannelEntry().Validate().is_ok());

	assert!(EventEntry().Validate().is_ok());

	let mut Row = BaseEntry();

	Row.Body.Proxy = Some(ProxyRef::New(
		"MainThreadConfiguration",

		"MainThreadConfigurationShape",
	));

	Row.Body.ChannelID = None;

	Row.Body.Shape = ShapeRef::None();

	Row.Body.EffectClaim = None;

	Row.Body.Transports = vec![Wire::TauriChannel];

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
