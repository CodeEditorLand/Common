//! # Transport::Manifest::Entry::Row::Entry: one transport manifest row

use serde::{Deserialize, Serialize};

use crate::IPC::Channel::Priority;
use super::super::Policy::{Cancellation, Backpressure, Reconnect};
use super::super::Priority::Serde as PrioritySerde;
use super::super::Reference::{
	ChannelId, EffectClaimRef, HandlerRef, ProxyRef, ShapeRef,
};
use super::super::Vocabulary::{Direction, Kind, Plane, Wire};

/// One transport manifest row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	/// Stable row id.
	pub ID:String,

	/// What the row describes.
	pub Kind:Kind::Enum,

	/// Which way the row flows.
	pub Direction:Direction::Enum,

	/// The primary carrier.
	pub Wire:Wire::Enum,

	/// The payload shape reference.
	pub Shape:ShapeRef::Struct,

	/// The proxy this row goes through, when any.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Proxy:Option<ProxyRef::Struct>,

	/// The handler that serves or emits the row.
	pub Handler:HandlerRef::Struct,

	/// The effect claim the row resolves to, when any.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub EffectClaim:Option<EffectClaimRef::Struct>,

	/// The channel this row belongs to, when any.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub ChannelId:Option<ChannelId::Struct>,

	/// Cancellation policy.
	pub Cancellation:Cancellation::Struct,

	/// Echo scheduler lane; the existing `IPC::Channel::Priority::Enum`.
	#[serde(with = "PrioritySerde")]
	pub Priority:Priority::Enum,

	/// The owning product plane.
	pub Owner:Plane::Enum,

	/// Every carrier that can carry the row; the primary `Wire` is included.
	#[serde(skip_serializing_if = "Vec::is_empty")]
	pub Transports:Vec<Wire::Enum>,
}

/// Validate this manifest row's own fields.
mod Validate;

/// The primary `Wire` and the `Transports` list must agree.
mod ValidateTransports;

/// `Kind` and `Direction` must agree.
mod ValidateDirection;
