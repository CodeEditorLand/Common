//! # Common::Test::TransportManifest::Entry::Entry_Refuses_Kind_Direction_Mismatch: Kind, direction and channel binding must agree.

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

/// Kind, direction and channel binding must agree.
#[test]
fn Fn() {
	let mut Row = BaseEntry();

	Row.Direction = Direction::HostToClient;

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.Kind = Kind::Notification;

	Row.Direction = Direction::Bidirectional;

	assert!(Row.Validate().is_err());

	let mut Row = EventEntry();

	Row.Direction = Direction::ClientToHost;

	assert!(Row.Validate().is_err());

	let mut Row = ChannelEntry();

	Row.ChannelId = None;

	assert!(Row.Validate().is_err());

	let mut Row = ChannelEntry();

	Row.Direction = Direction::HostToClient;

	assert!(Row.Validate().is_err());

	let mut Row = ChannelEntry();

	Row.Direction = Direction::Bidirectional;

	assert!(Row.Validate().is_ok());

	let mut Row = EventEntry();

	Row.Kind = Kind::ChannelEvent;

	assert!(Row.Validate().is_err());

	Row.ChannelId = Some(ChannelId::New("configuration"));

	assert!(Row.Validate().is_ok());

	Row.Direction = Direction::Bidirectional;

	assert!(Row.Validate().is_ok());

	Row.Direction = Direction::ClientToHost;

	assert!(Row.Validate().is_err());
}
