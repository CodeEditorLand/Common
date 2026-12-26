//! # Transport::Manifest::Entry::Row::Channel: one transport channel row

/// One transport channel row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {

	/// Stable channel id.
	pub ID:ChannelID::Struct,

	/// The primary carrier.
	pub Wire:Wire::Enum,

	/// The numeric channel id used on the wire; zero when the carrier has no
	/// numeric id.
	#[serde(rename = "NumericId")]
	pub NumericID:u32,

	/// What kind of channel this is.
	pub Kind:ChannelKind::Enum,

	/// Method names the channel exposes.
	#[serde(skip_serializing_if = "Vec::is_empty")]
	pub Methods:Vec<String>,

	/// Event names the channel delivers.
	#[serde(skip_serializing_if = "Vec::is_empty")]
	pub Events:Vec<String>,

	/// The proxy this channel goes through, when any.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Proxy:Option<ProxyRef::Struct>,

	/// The handler that serves the channel, when any.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Handler:Option<HandlerRef::Struct>,

	/// Cancellation policy.
	pub Cancellation:Cancellation::Struct,

	/// Backpressure policy.
	pub Backpressure:Backpressure::Struct,

	/// Reconnect policy.
	pub Reconnect:Reconnect::Struct,
}

/// Validate this channel row's own fields.
mod Validate;

/// `Kind` and the method/event lists must agree.
mod ValidateMethodsAndEvents;

use serde::{Deserialize, Serialize};

use super::super::{
	Policy::{Backpressure, Cancellation, Reconnect},
	Reference::{ChannelID, HandlerRef, ProxyRef},
	Vocabulary::{ChannelKind, Wire},
};
