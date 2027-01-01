//! # Transport::Manifest::Entry::Compact::Columns: packed column tables for the compact manifest rows
//!
//! ## Contract
//!
//! - `Entry::ColumnsEntryRow` and `Channel::ColumnsChannelRow` hold the
//!   manifest rows as parallel columns over one shared `Strings` pool: `u16`
//!   string indices, Copy vocabulary enums and flat index lists for the
//!   row-owned name lists.
//! - `MUST` keep index 0 of `Strings` the empty string: optional references and
//!   absent handler fields use index 0, and every present value is non-empty.
//! - `MUST` keep every column the same length as `ID`; `TransportStart`,
//!   `MethodStart` and `EventStart` are prefix sums with one more entry than
//!   the flattened list they index.
//! - `MUST` preserve row order and every value: the columns are a
//!   representation of the same manifest, not a second manifest.
//!
//! ## Limits
//!
//! - Read-only compile-time tables; no validation, lookup or dispatch lives
//!   here (`Validate` and `Lookup` own those). `Compact::Build` builds the
//!   owned rows.
//!
//! Schema index: `Columns` declares its children and owns no definition of its
//! own.

/// One packed transport channel column table.
pub mod Channel;

/// One packed transport manifest entry column table.
pub mod Entry;
