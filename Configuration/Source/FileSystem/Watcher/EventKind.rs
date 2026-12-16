//! # FileSystem::Watcher::EventKind: what a watcher observed
//!
//! Exports: `Enum`.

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
