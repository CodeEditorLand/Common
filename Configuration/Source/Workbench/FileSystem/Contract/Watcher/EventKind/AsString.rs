//! # FileSystem::Watcher::EventKind::AsString: Enum method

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

use super::Enum;
