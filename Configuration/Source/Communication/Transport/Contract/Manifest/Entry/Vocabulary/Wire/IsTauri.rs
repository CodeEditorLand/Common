//! # Transport::Manifest::Entry::Vocabulary::Wire::IsTauri: whether this is a Tauri wire

impl super::VocabularyWire {

	/// Whether this is a Tauri wire (`TauriIPC`, `TauriChannel` or
	/// `TauriEvents`).
	pub fn IsTauri(&self) -> bool {
		matches!(self, Self::TauriIPC | Self::TauriChannel | Self::TauriEvents)
	}
}
