//! # Transport::Manifest::Entry::Compact: packed static manifest columns and their owned-row builder
//!
//! ## Contract
//!
//! - `Columns::Entry::ColumnsEntryRow` and
//!   `Columns::Channel::ColumnsChannelRow` are the packed static forms of
//!   `Row::Entry::ColumnsEntryRow` and `Row::Channel::ColumnsChannelRow`:
//!   parallel columns over one shared `Strings` pool, `u16` string indices,
//!   Copy vocabulary enums and flat index lists for `Transports`, `Methods` and
//!   `Events`.
//! - `Build::Entries::Fn` and `Build::Channels::Fn` map one packed row at a
//!   time into the owned rows, allocating each `String`/`Vec` and using the
//!   existing `Cancellation::None()`, `Backpressure::None()` and
//!   `Reconnect::None()` policy owners.
//! - `MUST` preserve row order and every value: the columns are a
//!   representation of the same manifest, not a second manifest.
//!
//! ## Limits
//!
//! - Read-only compile-time tables; no validation, lookup or dispatch lives
//!   here (`Validate` and `Lookup` own those).
//! - Policies are the existing `None()` defaults; a non-default policy row
//!   needs the owned row type.
//!
//! Schema index: `Compact` declares its children and owns no definition of its
//! own.

/// Build the owned manifest rows from the packed column tables.
pub mod Build;

/// The packed transport manifest column tables.
pub mod Columns;
