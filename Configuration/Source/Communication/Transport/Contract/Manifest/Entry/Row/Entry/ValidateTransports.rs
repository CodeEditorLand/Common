//! # Transport::Manifest::Entry::Row::Entry::ValidateTransports: the primary Wire and the Transports list must agree

impl super::RowEntryRow {

	/// The primary `Wire` and the `Transports` list must agree.
	pub(super) fn ValidateTransports(&self) -> Result<(), String> {
		if self.Wire == Wire::None {
			if !self.Transports.is_empty() {
				return Err(format!(
					"entry {}: Wire=None requires an empty Transports list",

					self.ID
				));
			}

			return Ok(());
		}

		if self.Transports.is_empty() {
			return Err(format!(
				"entry {}: concrete Wire {} requires at least one Transport",

				self.ID, self.Wire
			));
		}

		if !self.Transports.contains(&self.Wire) {
			return Err(format!(
				"entry {}: Transports must contain the primary Wire {}",

				self.ID, self.Wire
			));
		}

		let mut Seen:BBTreeSet<Wire> = BBTreeSet::new();

		for Transport in &self.Transports {
			if *Transport == Wire::None {
				return Err(format!(
					"entry {}: Transports cannot contain Wire::None",

					self.ID
				));
			}

			if !Seen.insert(*Transport) {
				return Err(format!(
					"entry {}: duplicate transport {}",

					self.ID, Transport
				));
			}
		}

		Ok(())
	}
}

use bbtree::unsync::BBTreeSet;

use super::super::super::Vocabulary::Wire::VocabularyWire as Wire;
