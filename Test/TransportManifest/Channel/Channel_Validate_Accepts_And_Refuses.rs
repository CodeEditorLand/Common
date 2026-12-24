//! # Common::Test::TransportManifest::Channel::Channel_Validate_Accepts_And_Refuses: Valid call, event and duplex channels validate; malformed rows are refused.

/// Valid call, event and duplex channels validate; malformed rows are refused.
#[test]
fn Fn() {
	assert!(BaseChannel().Validate().is_ok());

	let mut Row = BaseChannel();

	Row.ID = ChannelId::New(String::new());

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.ID = ChannelId::New("configuration channel");

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Wire = Wire::None;

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Methods = Vec::new();

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Events = vec!["changed".to_string()];

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Kind = ChannelKind::Event;

	Row.Methods = Vec::new();

	Row.Events = vec!["changed".to_string()];

	assert!(Row.Validate().is_ok());

	let mut Row = BaseChannel();

	Row.Kind = ChannelKind::Event;

	Row.Methods = Vec::new();

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Kind = ChannelKind::Duplex;

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Kind = ChannelKind::Duplex;

	Row.Events = vec!["changed".to_string()];

	assert!(Row.Validate().is_ok());

	let mut Row = BaseChannel();

	Row.Methods = vec!["get".to_string(), "get".to_string()];

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Methods = vec![String::new()];

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Kind = ChannelKind::Duplex;

	Row.Events = vec!["changed".to_string(), "changed".to_string()];

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Proxy = Some(ProxyRef::New("", "MainThreadConfigurationShape"));

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Handler = Some(HandlerRef::New("", "Configuration::Get", "Fn"));

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Cancellation = Cancellation { Supported:true, Method:String::new() };

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Backpressure = Backpressure { Mode:BackpressureMode::None, Capacity:8 };

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Backpressure =
		Backpressure { Mode:BackpressureMode::Bounded, Capacity:0 };

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Backpressure =
		Backpressure { Mode:BackpressureMode::Bounded, Capacity:64 };

	assert!(Row.Validate().is_ok());

	let mut Row = BaseChannel();

	Row.Backpressure =
		Backpressure { Mode:BackpressureMode::DropOldest, Capacity:1 };

	assert!(Row.Validate().is_ok());

	let mut Row = BaseChannel();

	Row.Reconnect =
		Reconnect { Enabled:true, MaxAttempts:0, DelayMilliseconds:100 };

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Reconnect =
		Reconnect { Enabled:true, MaxAttempts:3, DelayMilliseconds:0 };

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Reconnect =
		Reconnect { Enabled:false, MaxAttempts:3, DelayMilliseconds:0 };

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Reconnect =
		Reconnect { Enabled:true, MaxAttempts:3, DelayMilliseconds:100 };

	assert!(Row.Validate().is_ok());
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
