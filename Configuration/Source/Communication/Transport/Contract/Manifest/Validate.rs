//! # Transport::Manifest::Validate: manifest row validation
//!
//! ## Contract
//!
//! - `Entry::Validate() -> Result<(), String>`: refuses an empty or
//!   whitespace-bearing `ID`, a malformed `Shape`/`Proxy`/`Handler`/
//!   `EffectClaim`/`ChannelID`, an inconsistent `Cancellation`, a `Wire`/`Kind`
//!   direction mismatch, a `ChannelCall`/`ChannelEvent` without a `ChannelID`,
//!   a concrete `Wire` missing from `Transports`, `Wire::None` with a non-empty
//!   `Transports`, `Wire::None` inside `Transports` and duplicate transports
//!   (mechanism: `Result`).
//! - `Channel::Validate() -> Result<(), String>`: refuses an empty or
//!   whitespace-bearing `ID`, `Wire::None`, a malformed optional
//!   `Proxy`/`Handler`, an inconsistent `Cancellation`/`Backpressure`/
//!   `Reconnect`, and a `Kind`/`Methods`/`Events` mismatch (`Call` has methods
//!   only, `Event` has events only, `Duplex` has both; names are non-empty,
//!   unique and whitespace-free).
//! - `Entries::Fn(&[Entry])`, `Channels::Fn(&[Channel])` and
//!   `Manifest::Fn(&[Entry], &[Channel])`: validate every row, refuse duplicate
//!   entry ids, duplicate channel ids, duplicate non-zero numeric channel ids
//!   and an entry `ChannelID` that resolves to no `Channel` row.
//! - `MUST NOT` accept a malformed row: every refusal above returns `Err`
//!   naming the offending row (mechanism: `Result`).
//! - The flat `Validate::Entries`, `Validate::Channels` and
//!   `Validate::Manifest` aliases keep direct callers working.
//!
//! ## Limits
//!
//! - Checks declaration consistency only; it does not read generated tables,
//!   Rest/Water facts or source files, and does not prove that a handler, proxy
//!   or effect claim exists in its owning table.
//! - Identifiers are checked for emptiness and whitespace/control characters,
//!   not for a per-kind grammar: a method may contain `$`, a wire may contain
//!   `:`/`/`, and neither spelling is interpreted here.
//! - Numeric channel ids are unique only among non-zero ids; zero means "no
//!   numeric id" and may repeat.

/// Validate a collection of entries: each row, then unique entry ids.
pub mod Entries;

/// Validate a collection of channels: each row, unique channel ids and unique
/// non-zero numeric channel ids.
pub mod Channels;

/// Validate the complete manifest: every entry and channel row, unique ids,
/// and every entry `ChannelID` resolving to a channel row.
pub mod Manifest;

/// Refuse an empty identifier or one carrying whitespace/control characters.
pub(in crate::Communication::Transport::Contract::Manifest) mod CheckIdentifier;

/// Refuse duplicate names inside one method or event list.
pub(in crate::Communication::Transport::Contract::Manifest) mod CheckUnique;

pub use Channels::Fn as Channels;

pub use Entries::Fn as Entries;

pub use Manifest::Fn as Manifest;
