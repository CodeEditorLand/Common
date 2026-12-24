//! # Common::Test::TransportManifest::Catalog::Catalog_Refuses_Invalid_Manifests: `Catalog::New` refuses a manifest that fails validation.

/// `Catalog::New` refuses a manifest that fails validation.
#[test]
fn Fn() {
	assert!(
		Catalog::New(vec![BaseEntry(), BaseEntry()], vec![BaseChannel()])
			.is_err()
	);

	assert!(Catalog::New(vec![ChannelEntry()], Vec::new()).is_err());

	let mut Bad = BaseEntry();

	Bad.Wire = Wire::None;

	assert!(Catalog::New(vec![Bad], vec![BaseChannel()]).is_err());

	assert!(Catalog::New(vec![BaseEntry()], vec![BaseChannel()]).is_ok());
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
