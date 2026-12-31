//! # Common::Test::TransportManifest: typed transport manifest contract tests
//!
//! ## Contract
//!
//! - `Wire_*`: every `Wire` maps onto the existing `Transport::Type::Enum`
//!   family, round-trips through `AsStr`/`FromStr`, and refuses an unknown or
//!   empty spelling.
//! - `Entry_*`: a valid entry, event and channel-call Container row validates;
//!   serde round-trips the row Body with the `Priority` lane name and identity
//!   equality (`NoticeID` == `Body.ID`) holds; empty/whitespace ids,
//!   inconsistent transports, kind/direction mismatches and malformed refs are
//!   refused.
//! - `Channel_*`: valid call/event/duplex rows validate; empty ids,
//!   `Wire::None`, kind/list mismatches, duplicate methods, malformed
//!   backpressure and reconnect policies are refused.
//! - `Validate_*` / `Catalog_*`: collection validation refuses duplicate ids
//!   and duplicate non-zero numeric ids; the manifest check refuses an
//!   unresolved `ChannelID`; `Catalog` lookups find rows by id, numeric id,
//!   kind, owner, priority, wire, channel and method.
//! - `Compact`: the packed static columns map one row at a time into the owned
//!   entries and channels with the same values, the absent-value index 0 and
//!   the existing `None()` policy defaults.
//! - `Policy`: the authored transport policy validates,
//!   carriers/channels/fields resolve self-consistently, coalescing rows
//!   resolve to themselves, missing or duplicate wires refuse, and
//!   frame/capacity constants satisfy structural invariants;
//!   generated-projection freshness is owned by the generator gate.
//! - `MUST` fail when a row is accepted despite violating the contract or when
//!   a lookup returns a wrong or default row (mechanism:
//!   `assert!`/`assert_eq!`).
//!
//! ## Limits
//!
//! - Pure in-memory tests: no filesystem I/O, no transport dispatch and no
//!   process; no checked-in generated artifact is embedded.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

/// Shared row fixtures: the valid request, channel-call, event and channel
/// rows used as mutation bases.
#[path = "TransportManifest/Support.rs"]
mod Support;

/// Wire and plane round-trip tests.
#[path = "TransportManifest/Wire.rs"]
mod Wire;

/// Entry row serde, validation and shape tests.
#[path = "TransportManifest/Entry.rs"]
mod Entry;

/// Channel row validation tests.
#[path = "TransportManifest/Channel.rs"]
mod Channel;

/// Compact borrowed row table mapping tests.
#[path = "TransportManifest/Compact.rs"]
mod Compact;

/// Collection and manifest validation tests.
#[path = "TransportManifest/Validate.rs"]
mod Validate;

/// Catalog lookup and refusal tests.
#[path = "TransportManifest/Catalog.rs"]
mod Catalog;

/// Generated transport policy agreement tests.
#[path = "TransportManifest/Policy.rs"]
mod Policy;
