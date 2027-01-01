//! # Common::Test::TransportManifest::Entry::Entry_Refuses_Kind_Direction_Mismatch: Kind, direction and channel binding must agree.

/// Kind, direction and channel binding must agree.
#[test]
fn Fn() {

	let mut Row = BaseEntry();

	Row.Body.Direction = Direction::HostToClient;

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.Body.Kind = Kind::Notification;

	Row.Body.Direction = Direction::Bidirectional;

	assert!(Row.Validate().is_err());

	let mut Row = EventEntry();

	Row.Body.Direction = Direction::ClientToHost;

	assert!(Row.Validate().is_err());

	let mut Row = ChannelEntry();

	Row.Body.ChannelID = None;

	assert!(Row.Validate().is_err());

	let mut Row = ChannelEntry();

	Row.Body.Direction = Direction::HostToClient;

	assert!(Row.Validate().is_err());

	let mut Row = ChannelEntry();

	Row.Body.Direction = Direction::Bidirectional;

	assert!(Row.Validate().is_ok());

	let mut Row = EventEntry();

	Row.Body.Kind = Kind::ChannelEvent;

	assert!(Row.Validate().is_err());

	Row.Body.ChannelID = Some(ChannelID::New("configuration"));

	assert!(Row.Validate().is_ok());

	Row.Body.Direction = Direction::Bidirectional;

	assert!(Row.Validate().is_ok());

	Row.Body.Direction = Direction::ClientToHost;

	assert!(Row.Validate().is_err());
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
