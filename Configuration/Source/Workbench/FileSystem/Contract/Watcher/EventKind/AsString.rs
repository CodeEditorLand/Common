//! # FileSystem::Watcher::EventKind::AsString: Enum method

use super::Enum;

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
