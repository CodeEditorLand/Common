//! # FileSystem::Watcher::EventKind::AsString: Enum method

impl WatcherEventKindEnum {

	/// The lowercase wire spelling of the kind.
	pub fn AsString(&self) -> &'static str {
		match self {
			WatcherEventKindEnum::Create => "create",

			WatcherEventKindEnum::Change => "change",

			WatcherEventKindEnum::Delete => "delete",
		}
	}
}

use super::WatcherEventKindEnum;
