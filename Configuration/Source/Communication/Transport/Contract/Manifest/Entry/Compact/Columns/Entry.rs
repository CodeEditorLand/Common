//! # Transport::Manifest::Entry::Compact::Columns::Entry: one packed transport manifest entry column table

/// One packed transport manifest entry column table: the same row data as
/// `Row::Entry::ColumnsEntryRow` held as parallel columns over `Strings`, in
/// declaration order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ColumnsEntryRow {
	/// The shared string pool; index 0 is the empty string and marks an absent
	/// optional reference.
	pub Strings: &'static [&'static str],

	/// Stable row id, as a `Strings` index.
	pub ID: &'static [u16],

	/// What the row describes.
	pub Kind: &'static [Kind::VocabularyKindEnum],

	/// Which way the row flows.
	pub Direction: &'static [Direction::VocabularyDirectionEnum],

	/// The primary carrier.
	pub Wire: &'static [Wire::VocabularyWire],

	/// Which owner the payload shape comes from; `ShapeSource::None` marks the
	/// empty shape.
	pub ShapeSource: &'static [ShapeSource::VocabularyShapeSource],

	/// The payload shape name, as a `Strings` index; 0 when `ShapeSource` is
	/// `None`.
	pub ShapeName: &'static [u16],

	/// The owning schema id, as a `Strings` index; 0 when `ShapeSource` is
	/// `None` or the shape carries no schema id.
	pub ShapeSchemaID: &'static [u16],

	/// The proxy name, as a `Strings` index; 0 when the row has no proxy.
	pub ProxyID: &'static [u16],

	/// The shape interface named in the proxy declaration, as a `Strings`
	/// index; 0 when the row has no proxy.
	pub ProxyInterface: &'static [u16],

	/// The handler wire name, as a `Strings` index.
	pub HandlerWire: &'static [u16],

	/// The handler module path, as a `Strings` index.
	pub HandlerModule: &'static [u16],

	/// The handler function name, as a `Strings` index.
	pub HandlerFunction: &'static [u16],

	/// The effect-claim domain, as a `Strings` index; 0 when the row has no
	/// effect claim.
	pub EffectClaimDomain: &'static [u16],

	/// The claimed method or pattern, as a `Strings` index; 0 when the row has
	/// no effect claim.
	pub EffectClaimMethod: &'static [u16],

	/// The channel id, as a `Strings` index; 0 when the row belongs to no
	/// channel.
	pub ChannelID: &'static [u16],

	/// Echo scheduler lane; the existing
	/// `IPC::Channel::Priority::ChannelPriorityEnum`.
	pub Priority: &'static [Priority::ChannelPriorityEnum],

	/// The owning product plane.
	pub Owner: &'static [Plane::VocabularyPlane],

	/// Prefix sums into `Transports`: row `Index` owns
	/// `Transports[TransportStart[Index]..TransportStart[Index + 1]]`.
	pub TransportStart: &'static [u16],

	/// Every carrier of every row, flattened in row order; the primary `Wire`
	/// is included for each row.
	pub Transports: &'static [Wire::VocabularyWire],
}

use crate::IPC::Channel::Priority;
use super::super::super::Vocabulary::{
	Direction,
	Kind,
	Plane,
	ShapeSource,
	Wire,
};
