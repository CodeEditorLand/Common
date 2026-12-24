//! # Common::Test::TransportManifest::Entry::Entry_Refuses_Bad_Identity: Empty, padded or whitespace-bearing ids are refused.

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

/// Empty, padded or whitespace-bearing ids are refused.
#[test]
fn Fn() {
	let mut Row = BaseEntry();

	Row.ID = String::new();

	assert!(Row.Validate().is_err());

	Row.ID = " ipc:configuration:get".to_string();

	assert!(Row.Validate().is_err());

	Row.ID = "ipc:configuration:get ".to_string();

	assert!(Row.Validate().is_err());

	Row.ID = "ipc:configuration get".to_string();

	assert!(Row.Validate().is_err());

	Row.ID = "ipc:configuration\tget".to_string();

	assert!(Row.Validate().is_err());
}
