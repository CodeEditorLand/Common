//! # Transport::Manifest::Entry::Row::Channel::ValidateMethodsAndEvents: Kind and the method/event lists must agree

impl super::RowChannelRow {

	/// `Kind` and the method/event lists must agree.
	pub(super) fn ValidateMethodsAndEvents(&self) -> Result<(), String> {
		match self.Kind {
			ChannelKind::Call => {
				if self.Methods.is_empty() {
					return Err(format!(
						"channel {}: Call requires at least one Method",

						self.ID
					));
				}

				if !self.Events.is_empty() {
					return Err(format!(
						"channel {}: Call cannot declare Events",

						self.ID
					));
				}
			},

			ChannelKind::Event => {
				if self.Events.is_empty() {
					return Err(format!(
						"channel {}: Event requires at least one Event",

						self.ID
					));
				}

				if !self.Methods.is_empty() {
					return Err(format!(
						"channel {}: Event cannot declare Methods",

						self.ID
					));
				}
			},

			ChannelKind::Duplex => {
				if self.Methods.is_empty() {
					return Err(format!(
						"channel {}: Duplex requires at least one Method",

						self.ID
					));
				}

				if self.Events.is_empty() {
					return Err(format!(
						"channel {}: Duplex requires at least one Event",

						self.ID
					));
				}
			},
		}

		let Row = format!("channel {}", self.ID);

		CheckUnique::Fn("method", &Row, &self.Methods)?;

		CheckUnique::Fn("event", &Row, &self.Events)?;

		Ok(())
	}
}

use crate::Transport::Manifest::Validate::CheckUnique;

use super::super::super::Vocabulary::ChannelKind::VocabularyChannelKindEnum as ChannelKind;
