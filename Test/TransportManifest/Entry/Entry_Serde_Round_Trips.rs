//! # Common::Test::TransportManifest::Entry::Entry_Serde_Round_Trips: The full entry row round-trips through serde with the declared spellings.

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

/// The full entry row round-trips through serde with the declared spellings.
#[test]
fn Fn() {
	let Original = BaseEntry();

	let Text = serde_json::to_string(&Original).expect("serialize");

	let Parsed:Entry = serde_json::from_str(&Text).expect("deserialize");

	assert_eq!(Original, Parsed);

	let Value:serde_json::Value =
		serde_json::from_str(&Text).expect("json value");

	assert_eq!(Value["Priority"], "High");

	assert_eq!(Value["Wire"], "TauriChannel");

	assert_eq!(Value["Transports"][0], "TauriChannel");

	assert_eq!(Value["Kind"], "Request");

	assert_eq!(Value["Direction"], "ClientToHost");

	assert_eq!(Value["Owner"], "Tauri");

	assert!(Value.get("Proxy").is_none());

	assert!(Value.get("ChannelId").is_none());
}
