//! # Transport::Manifest::Entry::Compact::Build::Entries: build the owned manifest entries from the packed entry columns

/// Build one owned manifest entry per packed column row, in declaration order.
pub fn Fn(
	Columns: &super::super::Columns::Entry::ColumnsEntryRow,
) -> Vec<EntryRow> {
	let Strings = Columns.Strings;

	let Count = Columns.ID.len();

	(0..Count)
		.map(|Index| {
			let Shape = match Columns.ShapeSource[Index] {
				ShapeSource::None => ShapeRef::None(),

				Source => {
					ShapeRef::New(
						Text(Strings, Columns.ShapeName, Index),
						Text(Strings, Columns.ShapeSchemaID, Index),
						Source,
					)
				},
			};

			let Proxy = Optional(Strings, Columns.ProxyID, Index).map(|ID| {
				ProxyRef::New(ID, Text(Strings, Columns.ProxyInterface, Index))
			});

			let EffectClaim =
				Optional(Strings, Columns.EffectClaimDomain, Index).map(
					|Domain| {
						EffectClaimRef::New(
							Domain,
							Text(Strings, Columns.EffectClaimMethod, Index),
						)
					},
				);

			let RowChannelID = Optional(Strings, Columns.ChannelID, Index)
				.map(|ID| ChannelID::New(ID));

			let Start = Columns.TransportStart[Index] as usize;

			let End = Columns.TransportStart[Index + 1] as usize;

			let ID = String::from(Text(Strings, Columns.ID, Index));

			Build_Entry_Row(
				ID.clone(),
				EntryBody {
					ID,

					Kind: Columns.Kind[Index],

					Direction: Columns.Direction[Index],

					Wire: Columns.Wire[Index],

					Shape,

					Proxy,

					Handler: HandlerRef::New(
						Text(Strings, Columns.HandlerWire, Index),
						Text(Strings, Columns.HandlerModule, Index),
						Text(Strings, Columns.HandlerFunction, Index),
					),

					EffectClaim,

					ChannelID: RowChannelID,

					Cancellation: Cancellation::None(),

					Priority: Columns.Priority[Index],

					Owner: Columns.Owner[Index],

					Transports: Columns.Transports[Start..End].to_vec(),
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

use crate::Transport::Manifest::Entry::{
	Build_Entry_Row,
	Cancellation,
	ChannelID,
	EffectClaimRef,
	EntryBody,
	EntryRow,
	HandlerRef,
	ProxyRef,
	ShapeRef,
	ShapeSource,
};
