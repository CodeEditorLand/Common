//! # Transport::Manifest::Entry::Compact::Entry: one compact borrowed transport manifest row

/// One compact borrowed transport manifest row: the same row data as
/// `Row::Entry::Struct` with `&'static str` references, Copy enums and a
/// `&'static` transports slice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Struct {

	/// Stable row id.
	pub ID:&'static str,

	/// What the row describes.
	pub Kind:Kind::Enum,

	/// Which way the row flows.
	pub Direction:Direction::Enum,

	/// The primary carrier.
	pub Wire:Wire::Enum,

	/// The payload shape reference, or `None` for the empty shape.
	pub Shape:Option<Shape>,

	/// The proxy this row goes through, when any.
	pub Proxy:Option<Proxy>,

	/// The handler that serves or emits the row.
	pub Handler:Handler,

	/// The effect claim the row resolves to, when any.
	pub EffectClaim:Option<EffectClaim>,

	/// The channel this row belongs to, when any.
	pub ChannelID:Option<&'static str>,

	/// Echo scheduler lane; the existing `IPC::Channel::Priority::Enum`.
	pub Priority:Priority::Enum,

	/// The owning product plane.
	pub Owner:Plane::Enum,

	/// Every carrier that can carry the row; the primary `Wire` is included.
	pub Transports:&'static [Wire::Enum],
}

use super::super::Vocabulary::{Direction, Kind, Plane, Wire};

use super::Reference::{EffectClaim, Handler, Proxy, Shape};

use crate::IPC::Channel::Priority;
