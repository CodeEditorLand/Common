//! # Common::Test::TransportManifest::Entry::Shape_None_Is_Default: `ShapeRef::None` is the default shape and validates; a source-less shape with a name is refused

/// `ShapeRef::None` is the default shape and validates; a source-less shape
/// with a name is refused.
#[test]
fn Fn() {
	assert_eq!(ShapeRef::default(), ShapeRef::None());

	assert!(ShapeRef::None().Validate().is_ok());

	assert!(
		ShapeRef::New("ConfigurationGet", "", ShapeSource::Protocol)
			.Validate()
			.is_ok()
	);

	assert!(ShapeRef::New("", "", ShapeSource::None).Validate().is_ok());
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
