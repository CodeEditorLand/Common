//! # Transport::Selector::Rank::SelectBest: selects the best transport based on context and capabilities

impl super::super::SelectionSelectorRow {
	/// Selects the best transport based on context and capabilities.
	///
	/// Admission runs first: a transport that cannot meet a required feature is
	/// excluded before any score is computed, so a required capability can
	/// never be outvoted by a preference.
	///
	/// # Errors
	///
	/// Returns `Error::Struct::NotFound` when every candidate is refused.
	pub fn SelectBest(
		&self,

		Context: &Context::MessageContextRow,
	) -> Result<String, Error::MessageErrorRow> {
		let mut Candidates = Vec::new();

		for TransportKind in self.PriorityOrder.iter() {
			match super::super::Admission::Fn(*TransportKind, Context) {
				super::super::Admission::SelectorAdmission::Refused(_) => {
					continue;
				},

				super::super::Admission::SelectorAdmission::Eligible => {},
			}

			Candidates.push((
				*TransportKind,
				self.CalculateScore(*TransportKind, Context),
			));
		}

		Candidates.sort_by(|Left, Right| Right.1.total_cmp(&Left.1));

		Candidates
			.first()
			.map(|(TransportKind, _)| TransportKind.AsString().to_string())
			.ok_or_else(|| {
				Error::MessageErrorRow::NotFound(
					"No suitable transport available for current context",
				)
			})
	}
}

use crate::Transport::{Context, Error};
