//! # Common::Test::TransportManifest::Entry::Entry_Refuses_Bad_Identity: Empty, padded or whitespace-bearing ids are refused.

/// Empty, padded or whitespace-bearing ids are refused.
#[test]
fn Fn() {

	let mut Row = BaseEntry();

	Row.Body.ID = String::new();


	Row.NoticeID = Row.Body.ID.clone();

	assert!(Row.Validate().is_err());

	Row.Body.ID = " ipc:configuration:get".to_string();


	Row.NoticeID = Row.Body.ID.clone();

	assert!(Row.Validate().is_err());

	Row.Body.ID = "ipc:configuration:get ".to_string();


	Row.NoticeID = Row.Body.ID.clone();

	assert!(Row.Validate().is_err());

	Row.Body.ID = "ipc:configuration get".to_string();


	Row.NoticeID = Row.Body.ID.clone();

	assert!(Row.Validate().is_err());

	Row.Body.ID = "ipc:configuration\tget".to_string();


	Row.NoticeID = Row.Body.ID.clone();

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
