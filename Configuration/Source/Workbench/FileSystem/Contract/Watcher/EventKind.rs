//! # FileSystem::Watcher::EventKind: what a watcher observed
//!
//! ## Contract
//!
//! - `WatcherEventKindEnum` names the change kinds `Create`, `Change` and
//!   `Delete`.
//! - `AsString(&self) -> &'static str` spells the kind lowercase (mechanism:
//!   `match`).
//!
//! ## Limits
//!
//! - Nothing at this level: plain enum; the watcher owns event construction.

/// The kind of event a watcher observed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WatcherEventKindEnum {
	/// A new entry appeared.
	Create,

	/// An existing entry changed.
	Change,

	/// An entry was removed.
	Delete,
}

mod AsString;
