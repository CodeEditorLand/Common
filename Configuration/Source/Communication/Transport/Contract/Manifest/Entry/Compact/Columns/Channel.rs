//! # Transport::Manifest::Entry::Compact::Columns::Channel: one packed transport channel column table

/// One packed transport channel column table: the same row data as
/// `Row::Channel::ColumnsChannelRow` held as parallel columns over `Strings`,
/// in declaration order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ColumnsChannelRow {
	/// The shared string pool; index 0 is the empty string and marks an absent
	/// optional reference or handler.
	pub Strings: &'static [&'static str],

	/// Stable channel id, as a `Strings` index.
	pub ID: &'static [u16],

	/// The primary carrier.
	pub Wire: &'static [Wire::VocabularyWire],

	/// The numeric channel id used on the wire; zero when the carrier has no
	/// numeric id.
	pub NumericID: &'static [u32],

	/// What kind of channel this is.
	pub Kind: &'static [ChannelKind::VocabularyChannelKindEnum],

	/// Prefix sums into `Methods`: row `Index` owns
	/// `Methods[MethodStart[Index]..MethodStart[Index + 1]]`.
	pub MethodStart: &'static [u16],

	/// Every method name of every row, as `Strings` indices, flattened in row
	/// order.
	pub Methods: &'static [u16],

	/// Prefix sums into `Events`: row `Index` owns
	/// `Events[EventStart[Index]..EventStart[Index + 1]]`.
	pub EventStart: &'static [u16],

	/// Every event name of every row, as `Strings` indices, flattened in row
	/// order.
	pub Events: &'static [u16],

	/// The proxy name, as a `Strings` index; 0 when the channel has no proxy.
	pub ProxyID: &'static [u16],

	/// The shape interface named in the proxy declaration, as a `Strings`
	/// index; 0 when the channel has no proxy.
	pub ProxyInterface: &'static [u16],

	/// The handler wire name, as a `Strings` index; 0 when the channel has no
	/// handler.
	pub HandlerWire: &'static [u16],

	/// The handler module path, as a `Strings` index; 0 when the channel has
	/// no handler.
	pub HandlerModule: &'static [u16],

	/// The handler function name, as a `Strings` index; 0 when the channel has
	/// no handler.
	pub HandlerFunction: &'static [u16],
}

use super::super::super::Vocabulary::{ChannelKind, Wire};
