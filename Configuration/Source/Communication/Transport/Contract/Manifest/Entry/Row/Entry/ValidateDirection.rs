//! # Transport::Manifest::Entry::Row::Entry::ValidateDirection: Kind and Direction must agree

impl super::RowEntryRow {

	/// `Kind` and `Direction` (and `ChannelID` for channel rows) must agree.
	pub(super) fn ValidateDirection(&self) -> Result<(), String> {
		match self.Kind {
			Kind::Request | Kind::Notification => {
				if self.Direction != Direction::ClientToHost {
					return Err(format!(
						"entry {}: {:?} must flow ClientToHost, got {:?}",

						self.ID, self.Kind, self.Direction
					));
				}
			},

			Kind::Event => {
				if self.Direction != Direction::HostToClient {
					return Err(format!(
						"entry {}: Event must flow HostToClient, got {:?}",

						self.ID, self.Direction
					));
				}
			},

			Kind::ChannelCall => {
				if !matches!(
					self.Direction,

					Direction::ClientToHost | Direction::Bidirectional
				) {
					return Err(format!(
						"entry {}: ChannelCall must flow ClientToHost or \
						 Bidirectional, got {:?}",
						self.ID, self.Direction
					));
				}

				if self.ChannelID.is_none() {
					return Err(format!(
						"entry {}: ChannelCall requires a ChannelID",

						self.ID
					));
				}
			},

			Kind::ChannelEvent => {
				if !matches!(
					self.Direction,

					Direction::HostToClient | Direction::Bidirectional
				) {
					return Err(format!(
						"entry {}: ChannelEvent must flow HostToClient or \
						 Bidirectional, got {:?}",
						self.ID, self.Direction
					));
				}

				if self.ChannelID.is_none() {
					return Err(format!(
						"entry {}: ChannelEvent requires a ChannelID",

						self.ID
					));
				}
			},
		}

		Ok(())
	}
}

use super::super::super::Vocabulary::{
	Direction::VocabularyDirectionEnum as Direction,
	Kind::VocabularyKindEnum as Kind,
};
