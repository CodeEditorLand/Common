//! # Transport::Manifest::Lookup: manifest lookups
//!
//! ## Contract
//!
//! - `Catalog` is the validated, owned manifest (`Entries`, `Channels`);
//!   `Catalog::New(Entries, Channels) -> Result<Self, String>` runs
//!   `Validate::Manifest` and refuses a malformed or duplicate-id manifest.
//! - `Catalog::Entry(ID)` and `Catalog::Channel(ID)`: id lookup, `None` when
//!   absent (mechanism: linear scan).
//! - `Catalog::ChannelByNumericId(NumericId)`: non-zero numeric channel id
//!   lookup, `None` when absent or zero.
//! - `Catalog::EntriesByKind(Kind)`, `EntriesByOwner(Plane)`,
//!   `EntriesByPriority(Priority::Enum)` and `EntriesByWire(Wire)`: filtered
//!   entry lists in declaration order; `EntriesByWire` reads the primary
//!   `Entry::Wire`, `EntriesForChannel(Channel)` reads `Entry::ChannelId`.
//! - `Catalog::ChannelsByWire(Wire)` and `ChannelForMethod(Method)`: filtered
//!   channel lists and the first channel whose `Methods` names `Method`.
//! - `FindEntry(Entries, ID)` and `FindChannel(Channels, ID)`: stateless slice
//!   lookups for callers that do not own a `Catalog`.
//! - `MUST NOT` return a row for an unknown id: every lookup returns `None`
//!   rather than a default row (mechanism: `Option`).
//!
//! ## Limits
//!
//! - Linear scans over the rows: the manifest is hundreds of rows, so no
//!   persistent index is maintained; `Catalog` owns its rows and is not a live
//!   view of a generated table.
//! - `ChannelForMethod` returns the first matching channel when two channels
//!   declare the same method; it does not detect that ambiguity.

use super::{
	Entry::{Channel, Entry, Kind, Plane, Wire},
	Validate,
};
use crate::IPC::Channel::Priority;

/// The validated, owned manifest catalog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Catalog {
	/// The manifest entries, in declaration order.
	pub Entries:Vec<Entry>,

	/// The manifest channels, in declaration order.
	pub Channels:Vec<Channel>,
}

impl Catalog {
	/// Build a catalog after validating every row, id and channel reference.
	///
	/// # Errors
	///
	/// Returns the first `Validate::Manifest` refusal.
	pub fn New(
		Entries:Vec<Entry>,

		Channels:Vec<Channel>,
	) -> Result<Self, String> {
		Validate::Manifest(&Entries, &Channels)?;

		Ok(Self { Entries, Channels })
	}

	/// Find an entry by its id.
	pub fn Entry(&self, ID:&str) -> Option<&Entry> {
		FindEntry(&self.Entries, ID)
	}

	/// Find a channel by its id.
	pub fn Channel(&self, ID:&str) -> Option<&Channel> {
		FindChannel(&self.Channels, ID)
	}

	/// Find a channel by its non-zero numeric id.
	pub fn ChannelByNumericId(&self, NumericId:u32) -> Option<&Channel> {
		if NumericId == 0 {
			return None;
		}

		self.Channels.iter().find(|Each| Each.NumericId == NumericId)
	}

	/// Entries of one kind, in declaration order.
	pub fn EntriesByKind(&self, Kind:Kind) -> Vec<&Entry> {
		self.Entries.iter().filter(|Each| Each.Kind == Kind).collect()
	}

	/// Entries owned by one plane, in declaration order.
	pub fn EntriesByOwner(&self, Owner:Plane) -> Vec<&Entry> {
		self.Entries.iter().filter(|Each| Each.Owner == Owner).collect()
	}

	/// Entries in one scheduler lane, in declaration order.
	pub fn EntriesByPriority(&self, Priority:Priority::Enum) -> Vec<&Entry> {
		self.Entries.iter().filter(|Each| Each.Priority == Priority).collect()
	}

	/// Entries whose primary wire is `Wire`, in declaration order.
	pub fn EntriesByWire(&self, Wire:Wire) -> Vec<&Entry> {
		self.Entries.iter().filter(|Each| Each.Wire == Wire).collect()
	}

	/// Entries bound to a channel id, in declaration order.
	pub fn EntriesForChannel(&self, Channel:&str) -> Vec<&Entry> {
		self.Entries
			.iter()
			.filter(|Each| {
				Each.ChannelId.as_ref().is_some_and(|ID| ID.AsStr() == Channel)
			})
			.collect()
	}

	/// Channels carried by `Wire`, in declaration order.
	pub fn ChannelsByWire(&self, Wire:Wire) -> Vec<&Channel> {
		self.Channels.iter().filter(|Each| Each.Wire == Wire).collect()
	}

	/// The first channel whose `Methods` names `Method`.
	pub fn ChannelForMethod(&self, Method:&str) -> Option<&Channel> {
		self.Channels
			.iter()
			.find(|Each| Each.Methods.iter().any(|Name| Name == Method))
	}
}

/// Find an entry by id in a slice of entries.
pub fn FindEntry<'A>(Entries:&'A [Entry], ID:&str) -> Option<&'A Entry> {
	Entries.iter().find(|Each| Each.ID == ID)
}

/// Find a channel by id in a slice of channels.
pub fn FindChannel<'A>(Channels:&'A [Channel], ID:&str) -> Option<&'A Channel> {
	Channels.iter().find(|Each| Each.ID.AsStr() == ID)
}
