//! # Transport::Manifest::Entry::Compact: borrowed static manifest rows and their owned-row builder
//!
//! ## Contract
//!
//! - `Entry::Struct` and `Channel::Struct` are the compact borrowed forms of
//!   `Row::Entry::Struct` and `Row::Channel::Struct`: `&'static str` references,
//!   Copy vocabulary enums and `&'static` slices for `Transports`, `Methods`
//!   and `Events`.
//! - `Reference` owns the compact `&'static str` shape, proxy, handler and
//!   effect-claim references.
//! - `Build::Entries::Fn` and `Build::Channels::Fn` map one compact row at a
//!   time into the owned rows, allocating each `String`/`Vec` and using the
//!   existing `Cancellation::None()`, `Backpressure::None()` and
//!   `Reconnect::None()` policy owners.
//! - `MUST` preserve row order and every value: the compact rows are a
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

/// Build the owned manifest rows from the compact borrowed rows.
pub mod Build;

/// One compact borrowed transport channel row.
pub mod Channel;

/// One compact borrowed transport manifest row.
pub mod Entry;

/// Compact borrowed reference structs used by the compact rows.
pub mod Reference;
