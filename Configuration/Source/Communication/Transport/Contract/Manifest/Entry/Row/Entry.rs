//! # Transport::Manifest::Entry::Row::Entry: one transport manifest row

/// One transport manifest row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RowEntryRow {
	/// Stable row id.
	pub ID: String,

	/// What the row describes.
	pub Kind: Kind::VocabularyKindEnum,

	/// Which way the row flows.
	pub Direction: Direction::VocabularyDirectionEnum,

	/// The primary carrier.
	pub Wire: Wire::VocabularyWire,

	/// The payload shape reference.
	pub Shape: ShapeRef::ReferenceShapeRef,

	/// The proxy this row goes through, when any.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Proxy: Option<ProxyRef::ReferenceProxyRef>,

	/// The handler that serves or emits the row.
	pub Handler: HandlerRef::ReferenceHandlerRef,

	/// The effect claim the row resolves to, when any.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub EffectClaim: Option<EffectClaimRef::ReferenceEffectClaimRef>,

	/// The channel this row belongs to, when any.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub ChannelID: Option<ChannelID::ReferenceChannelID>,

	/// Cancellation policy.
	pub Cancellation: Cancellation::PolicyCancellationRow,

	/// Echo scheduler lane; the existing
	/// `IPC::Channel::Priority::ChannelPriorityEnum`.
	#[serde(with = "PrioritySerde")]
	pub Priority: Priority::ChannelPriorityEnum,

	/// The owning product plane.
	pub Owner: Plane::VocabularyPlane,

	/// Every carrier that can carry the row; the primary `Wire` is included.
	#[serde(skip_serializing_if = "Vec::is_empty")]
	pub Transports: Vec<Wire::VocabularyWire>,
}

/// Validate this manifest row's own fields.
mod Validate;

/// The primary `Wire` and the `Transports` list must agree.
mod ValidateTransports;

/// `Kind` and `Direction` must agree.
mod ValidateDirection;

use serde::{Deserialize, Serialize};

use crate::IPC::Channel::Priority;
use super::super::{
	Policy::{Backpressure, Cancellation, Reconnect},
	Priority::Serde as PrioritySerde,
	Reference::{ChannelID, EffectClaimRef, HandlerRef, ProxyRef, ShapeRef},
	Vocabulary::{Direction, Kind, Plane, Wire},
};
