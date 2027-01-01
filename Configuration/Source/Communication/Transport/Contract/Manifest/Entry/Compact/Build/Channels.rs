//! # Transport::Manifest::Entry::Compact::Build::Channels: build the owned manifest channels from the packed channel columns

/// Build one owned manifest channel per packed column row, in declaration
/// order.
pub fn Fn(
	Columns: &super::super::Columns::Channel::ColumnsChannelRow,
) -> Vec<ChannelRow> {
	let Strings = Columns.Strings;

	let Count = Columns.ID.len();

	(0..Count)
		.map(|Index| {
			let Methods =
				Names(Strings, Columns.Methods, Columns.MethodStart, Index);

			let Events =
				Names(Strings, Columns.Events, Columns.EventStart, Index);

			let Proxy = Optional(Strings, Columns.ProxyID, Index).map(|ID| {
				ProxyRef::New(ID, Text(Strings, Columns.ProxyInterface, Index))
			});

			let Handler =
				Optional(Strings, Columns.HandlerWire, Index).map(|Wire| {
					HandlerRef::New(
						Wire,
						Text(Strings, Columns.HandlerModule, Index),
						Text(Strings, Columns.HandlerFunction, Index),
					)
				});

			let ID = ChannelID::New(Text(Strings, Columns.ID, Index));

			Build_Channel_Row(
				ID.AsStr().to_string(),
				ChannelBody {
					ID,

					Wire: Columns.Wire[Index],

					NumericID: Columns.NumericID[Index],

					Kind: Columns.Kind[Index],

					Methods,

					Events,

					Proxy,

					Handler,

					Cancellation: Cancellation::None(),

					Backpressure: Backpressure::None(),

					Reconnect: Reconnect::None(),
				},
			)
		})
		.collect()
}

/// The string at `Column[Index]` in the shared pool.
fn Text(
	Strings: &[&'static str],

	Column: &[u16],

	Index: usize,
) -> &'static str {
	Strings[Column[Index] as usize]
}

/// The string at `Column[Index]`, or `None` when the index is the absent
/// value 0.
fn Optional(
	Strings: &[&'static str],

	Column: &[u16],

	Index: usize,
) -> Option<&'static str> {
	match Text(Strings, Column, Index) {
		"" => None,

		Value => Some(Value),
	}
}

/// The owned names of row `Index`: the pooled strings in
/// `Values[Start[Index]..Start[Index + 1]]`.
fn Names(
	Strings: &[&'static str],

	Values: &[u16],

	Start: &[u16],

	Index: usize,
) -> Vec<String> {
	let From = Start[Index] as usize;

	let To = Start[Index + 1] as usize;

	Values[From..To]
		.iter()
		.map(|Value| String::from(Strings[*Value as usize]))
		.collect()
}

use crate::Transport::Manifest::Entry::{
	Backpressure,
	Build_Channel_Row,
	Cancellation,
	ChannelBody,
	ChannelID,
	ChannelRow,
	HandlerRef,
	ProxyRef,
	Reconnect,
};
