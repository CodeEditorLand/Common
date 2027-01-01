//! # Common::Test::TransportManifest::Validate::Validate_Manifest_Resolves_Channel_IDs: The manifest check resolves every entry `ChannelID` to a channel row.

/// The manifest check resolves every entry `ChannelID` to a channel row.
#[test]
fn Fn() {

	let ChannelRow = BaseChannel();

	assert!(
		Validate::Manifest(
			&[BaseEntry(), ChannelEntry()],

			&[ChannelRow.clone()]
		)
		.is_ok()
	);

	assert!(Validate::Manifest(&[ChannelEntry()], &[]).is_err());

	let mut Unknown = ChannelEntry();

	Unknown.Body.ChannelID = Some(ChannelID::New("missing"));

	assert!(Validate::Manifest(&[Unknown], &[ChannelRow]).is_err());

	assert!(Validate::Manifest(&[BaseEntry(), BaseEntry()], &[]).is_err());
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
