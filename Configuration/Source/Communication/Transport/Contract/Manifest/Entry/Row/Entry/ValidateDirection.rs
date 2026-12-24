//! # Transport::Manifest::Entry::Row::Entry::ValidateDirection: Kind and Direction must agree

use super::super::super::Vocabulary::Direction::Enum as Direction;
use super::super::super::Vocabulary::Kind::Enum as Kind;

impl super::Struct {
	/// `Kind` and `Direction` (and `ChannelId` for channel rows) must agree.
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

				if self.ChannelId.is_none() {
					return Err(format!(
						"entry {}: ChannelCall requires a ChannelId",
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

				if self.ChannelId.is_none() {
					return Err(format!(
						"entry {}: ChannelEvent requires a ChannelId",
						self.ID
					));
				}
			},
		}

		Ok(())
	}
}
