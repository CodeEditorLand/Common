//! # Transport::Manifest::Lookup: manifest lookups
//!
//! ## Contract
//!
//! - `Record::LookupRecordRow` is the validated, owned manifest (`Entries`,
//!   `Channels`); `Record::Build::New::Fn(Entries, Channels) -> Result<Self,
//!   String>` runs `Validate::Manifest` and refuses a malformed or duplicate-id
//!   manifest.
//! - `Catalog::Entry(ID)` and `Catalog::Channel(ID)`: id lookup, `None` when
//!   absent (mechanism: linear scan).
//! - `Catalog::ChannelByNumericID(NumericID)`: non-zero numeric channel id
//!   lookup, `None` when absent or zero.
//! - `Catalog::EntriesByKind(Kind)`, `EntriesByOwner(Plane)`,
//!   `EntriesByPriority(Priority::ChannelPriorityEnum)` and
//!   `EntriesByWire(Wire)`: filtered entry lists in declaration order;
//!   `EntriesByWire` reads the primary `Entry::Wire`,
//!   `EntriesForChannel(Channel)` reads `Entry::ChannelID`.
//! - `Catalog::ChannelsByWire(Wire)` and `ChannelForMethod(Method)`: filtered
//!   channel lists and the first channel whose `Methods` names `Method`.
//! - `FindEntry::Fn(Entries, ID)` and `FindChannel::Fn(Channels, ID)`:
//!   stateless slice lookups for callers that do not own a `Catalog`.
//! - `MUST NOT` return a row for an unknown id: every lookup returns `None`
//!   rather than a default row (mechanism: `Option`).
//! - The flat `Lookup::Catalog`, `Lookup::FindEntry` and `Lookup::FindChannel`
//!   names remain as aliases for direct callers.
//!
//! ## Limits
//!
//! - Linear scans over the rows: the manifest is hundreds of rows, so no
//!   persistent index is maintained; `Catalog` owns its rows and is not a live
//!   view of a generated table.
//! - `ChannelForMethod` returns the first matching channel when two channels
//!   declare the same method; it does not detect that ambiguity.

/// The validated, owned manifest catalog.
pub mod Record;

/// Find an entry by id in a slice of entries.
pub mod FindEntry;

/// Find a channel by id in a slice of channels.
pub mod FindChannel;

pub use FindChannel::Fn as FindChannel;
pub use FindEntry::Fn as FindEntry;
pub use Record::LookupRecordRow as Catalog;
