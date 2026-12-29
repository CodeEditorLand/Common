//! # Transport::Manifest::Entry::Compact::Channel: one compact borrowed transport channel row

/// One compact borrowed transport channel row: the same row data as
/// `Row::Channel::Struct` with `&'static str` references, Copy enums and
/// `&'static` name slices.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Struct {

	/// Stable channel id.
	pub ID:&'static str,

	/// The primary carrier.
	pub Wire:Wire::Enum,

	/// The numeric channel id used on the wire; zero when the carrier has no
	/// numeric id.
	pub NumericID:u32,

	/// What kind of channel this is.
	pub Kind:ChannelKind::Enum,

	/// Method names the channel exposes.
	pub Methods:&'static [&'static str],

	/// Event names the channel delivers.
	pub Events:&'static [&'static str],

	/// The proxy this channel goes through, when any.
	pub Proxy:Option<Proxy>,

	/// The handler that serves the channel, when any.
	pub Handler:Option<Handler>,
}

use super::super::Vocabulary::{ChannelKind, Wire};

use super::Reference::{Handler, Proxy};
