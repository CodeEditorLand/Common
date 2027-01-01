//! # Common::Test::TransportManifest::Channel::Channel_Validate_Accepts_And_Refuses: Valid call, event and duplex channels validate; malformed rows are refused.

/// Valid call, event and duplex channels validate; malformed rows are refused.
#[test]
fn Fn() {
	assert!(BaseChannel().Validate().is_ok());

	let mut Row = BaseChannel();

	Row.Body.ID = ChannelID::New(String::new());

	Row.NoticeID = Row.Body.ID.AsStr().to_string();

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Body.ID = ChannelID::New("configuration channel");

	Row.NoticeID = Row.Body.ID.AsStr().to_string();

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Body.Wire = Wire::None;

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Body.Methods = Vec::new();

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Body.Events = vec!["changed".to_string()];

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Body.Kind = ChannelKind::Event;

	Row.Body.Methods = Vec::new();

	Row.Body.Events = vec!["changed".to_string()];

	assert!(Row.Validate().is_ok());

	let mut Row = BaseChannel();

	Row.Body.Kind = ChannelKind::Event;

	Row.Body.Methods = Vec::new();

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Body.Kind = ChannelKind::Duplex;

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Body.Kind = ChannelKind::Duplex;

	Row.Body.Events = vec!["changed".to_string()];

	assert!(Row.Validate().is_ok());

	let mut Row = BaseChannel();

	Row.Body.Methods = vec!["get".to_string(), "get".to_string()];

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Body.Methods = vec![String::new()];

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Body.Kind = ChannelKind::Duplex;

	Row.Body.Events = vec!["changed".to_string(), "changed".to_string()];

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Body.Proxy = Some(ProxyRef::New("", "MainThreadConfigurationShape"));

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Body.Handler = Some(HandlerRef::New("", "Configuration::Get", "Fn"));

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Body.Cancellation =
		Cancellation { Supported: true, Method: String::new() };

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Body.Backpressure =
		Backpressure { Mode: BackpressureMode::None, Capacity: 8 };

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Body.Backpressure =
		Backpressure { Mode: BackpressureMode::Bounded, Capacity: 0 };

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Body.Backpressure =
		Backpressure { Mode: BackpressureMode::Bounded, Capacity: 64 };

	assert!(Row.Validate().is_ok());

	let mut Row = BaseChannel();

	Row.Body.Backpressure =
		Backpressure { Mode: BackpressureMode::DropOldest, Capacity: 1 };

	assert!(Row.Validate().is_ok());

	let mut Row = BaseChannel();

	Row.Body.Reconnect =
		Reconnect { Enabled: true, MaxAttempts: 0, DelayMilliseconds: 100 };

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Body.Reconnect =
		Reconnect { Enabled: true, MaxAttempts: 3, DelayMilliseconds: 0 };

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Body.Reconnect =
		Reconnect { Enabled: false, MaxAttempts: 3, DelayMilliseconds: 0 };

	assert!(Row.Validate().is_err());

	let mut Row = BaseChannel();

	Row.Body.Reconnect =
		Reconnect { Enabled: true, MaxAttempts: 3, DelayMilliseconds: 100 };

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
