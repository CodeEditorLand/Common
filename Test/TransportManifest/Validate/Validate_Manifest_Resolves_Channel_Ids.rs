//! # Common::Test::TransportManifest::Validate::Validate_Manifest_Resolves_Channel_Ids: The manifest check resolves every entry `ChannelId` to a channel row.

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

/// The manifest check resolves every entry `ChannelId` to a channel row.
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

	Unknown.ChannelId = Some(ChannelId::New("missing"));

	assert!(Validate::Manifest(&[Unknown], &[ChannelRow]).is_err());

	assert!(Validate::Manifest(&[BaseEntry(), BaseEntry()], &[]).is_err());
}
