//! # Common::Test::TransportManifest::Entry::Entry_Refuses_Malformed_Refs: Malformed shape, proxy, handler, effect-claim, channel-id and cancellation

/// Malformed shape, proxy, handler, effect-claim, channel-id and cancellation
/// values are refused.
#[test]
fn Fn() {
	let mut Row = BaseEntry();

	Row.Proxy = Some(ProxyRef::New("", "MainThreadConfigurationShape"));

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.Proxy = Some(ProxyRef::New("MainThreadConfiguration", ""));

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.EffectClaim = Some(EffectClaimRef::New("", "configuration:get"));

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.EffectClaim = Some(EffectClaimRef::New("Configuration", ""));

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.Handler = HandlerRef::New("", "Configuration::Get", "Fn");

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.Handler = HandlerRef::New("configuration:get", "", "Fn");

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.Handler =
		HandlerRef::New("configuration:get", "Configuration::Get", "");

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.Shape = ShapeRef::New("ConfigurationGet", "", ShapeSource::None);

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.Shape = ShapeRef::New("", "", ShapeSource::Rest);

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.Shape =
		ShapeRef::New("ConfigurationGet", "bad schema id", ShapeSource::Rest);

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.ChannelId = Some(ChannelId::New(""));

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.Cancellation = Cancellation { Supported:true, Method:String::new() };

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.Cancellation =
		Cancellation { Supported:false, Method:"$cancel".to_string() };

	assert!(Row.Validate().is_err());

	let mut Row = BaseEntry();

	Row.Cancellation = Cancellation::None();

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
