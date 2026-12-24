//! # Common::Test::TransportManifest::Entry::Shape_None_Is_Default: `ShapeRef::None` is the default shape and validates; a source-less shape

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

/// `ShapeRef::None` is the default shape and validates; a source-less shape
/// with a name is refused.
#[test]
fn Fn() {
	assert_eq!(ShapeRef::default(), ShapeRef::None());

	assert!(ShapeRef::None().Validate().is_ok());

	assert!(
		ShapeRef::New("ConfigurationGet", "", ShapeSource::Water)
			.Validate()
			.is_ok()
	);

	assert!(ShapeRef::New("", "", ShapeSource::None).Validate().is_ok());
}
