//! # FileSystem::Watcher::EventKind: what a watcher observed
//!
//! ## Contract
//!
//! - `Enum` names the change kinds `Create`, `Change` and `Delete`.
//! - `AsString(&self) -> &'static str` spells the kind lowercase (mechanism:
//!   `match`).
//!
//! ## Limits
//!
//! - Nothing at this level: plain enum; the watcher owns event construction.

/// The kind of event a watcher observed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Enum {

	/// A new entry appeared.
	Create,

	/// An existing entry changed.
	Change,

	/// An entry was removed.
	Delete,
}

impl Enum {

	/// The lowercase wire spelling of the kind.
	pub fn AsString(&self) -> &'static str {
		match self {
			Enum::Create => "create",

			Enum::Change => "change",

			Enum::Delete => "delete",
		}
	}
}
