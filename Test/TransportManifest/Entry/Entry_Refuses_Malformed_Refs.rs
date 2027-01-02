//! # Common::Test::TransportManifest::Entry::Entry_Refuses_Malformed_Refs: malformed shape, proxy, handler, effect-claim, channel-id and cancellation values are refused

/// Malformed shape, proxy, handler, effect-claim, channel-id and cancellation
/// values are refused.
#[test]
fn Fn() {
	let mut Row = BaseEntry();

	Row.Body.Proxy = Some(ProxyRef::New("", "MainThreadConfigurationShape"));

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.Body.Proxy = Some(ProxyRef::New("MainThreadConfiguration", ""));

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.Body.EffectClaim = Some(EffectClaimRef::New("", "configuration:get"));

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.Body.EffectClaim = Some(EffectClaimRef::New("Configuration", ""));

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.Body.Handler = HandlerRef::New("", "Configuration::Get", "Fn");

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.Body.Handler = HandlerRef::New("configuration:get", "", "Fn");

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.Body.Handler =
		HandlerRef::New("configuration:get", "Configuration::Get", "");

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.Body.Shape = ShapeRef::New("ConfigurationGet", "", ShapeSource::None);

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.Body.Shape = ShapeRef::New("", "", ShapeSource::Rest);

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.Body.Shape =
		ShapeRef::New("ConfigurationGet", "bad schema id", ShapeSource::Rest);

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.Body.ChannelID = Some(ChannelID::New(""));

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.Body.Cancellation =
		Cancellation { Supported: true, Method: String::new() };

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.Body.Cancellation =
		Cancellation { Supported: false, Method: "$cancel".to_string() };

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.Body.Cancellation = Cancellation::None();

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
