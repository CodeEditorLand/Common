//! # Common::Test::TransportManifest::Entry::Entry_Validate_Accepts_Valid_Rows: A valid request, channel-call and event row all validate.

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

/// A valid request, channel-call and event row all validate.
#[test]
fn Fn() {
	assert!(BaseEntry().Validate().is_ok());

	assert!(ChannelEntry().Validate().is_ok());

	assert!(EventEntry().Validate().is_ok());

	let mut Row = BaseEntry();

	Row.Proxy = Some(ProxyRef::New(
		"MainThreadConfiguration",
		"MainThreadConfigurationShape",
	));

	Row.ChannelId = None;

	Row.Shape = ShapeRef::None();

	Row.EffectClaim = None;

	Row.Transports = vec![Wire::TauriChannel];

	assert!(Row.Validate().is_ok());
}
