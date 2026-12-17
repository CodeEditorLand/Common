//! # FileSystem::Watcher::EventKind: what a watcher observed
//!
//! ## What this is
//!
//! The kind of change a watcher observed (`Create`, `Change`, `Delete`),
//! with `AsString` spelling it lowercase.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a plain enum; the watcher owns event
//!   construction.

/// The kind of event a watcher observed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Enum {
	Create,

	Change,

	Delete,
}

impl Enum {
	pub fn AsString(&self) -> &'static str {
		match self {
			Enum::Create => "create",

			Enum::Change => "change",

			Enum::Delete => "delete",
		}
	}
}
