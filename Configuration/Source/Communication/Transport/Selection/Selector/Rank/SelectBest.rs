//! # Transport::Selector::Rank::SelectBest: selects the best transport based on context and capabilities

use crate::Transport::{Context, Error};

impl super::super::Struct {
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

		Context:&Context::Struct,
	) -> Result<String, Error::Struct> {
		let mut Candidates = Vec::new();

		for TransportKind in self.PriorityOrder.iter() {
			match super::super::Admission::Decide::Fn(*TransportKind, Context) {
				super::super::Admission::Enum::Refused(_) => continue,

				super::super::Admission::Enum::Eligible => {},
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
				Error::Struct::NotFound(
					"No suitable transport available for current context",
				)
			})
	}
}
