//! # FeatureAvailability::SelectProfile: pick the generated snapshot for a build
//!
//! ## Contract
//!
//! - `Fn(Candidates, Compiled, Flavor)` returns the index into `Candidates` of
//!   the generated profile snapshot that matches the compiled build.
//! - A candidate matches when every Cargo feature it lists is compiled. Among
//!   matching candidates the one with the most compiled features wins; a
//!   non-empty `Flavor` hint prefers candidates of that flavor before count,
//!   and declaration order breaks remaining ties.
//! - When no candidate is a full subset, the candidate with the largest
//!   compiled intersection wins (same flavor and declaration-order tie breaks).
//!   `None` only for an empty candidate list.
//! - `Ambiguous` reports whether more than one candidate tied for the winning
//!   match, so the caller can surface a warning naming the tied profiles.
//!
//! ## Limits
//!
//! - Pure: reads no environment and no generated table; the caller builds the
//!   candidate slice from the generated manifest and passes the compiled gate
//!   function and optional flavor hint.

/// One generated profile candidate for selection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Candidate<'a> {

	/// Generated profile name.
	pub Name:&'a str,

	/// Product flavor declared by the profile.
	pub Flavor:&'a str,

	/// Cargo features selected by the profile.
	pub CargoFeatures:&'a [&'a str],
}

/// The selected candidate and whether the choice was ambiguous.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Selection {

	/// Index into the candidate slice.
	pub Index:usize,

	/// Whether more than one candidate tied for the winning match.
	pub Ambiguous:bool,

	/// Whether the winner matched every listed Cargo feature (a full subset).
	pub Exact:bool,
}

/// Picks the generated profile snapshot that matches the compiled build.
pub fn Fn(
	Candidates:&[Candidate<'_>],

	Compiled:&dyn Fn(&str) -> bool,

	Flavor:Option<&str>,
) -> Option<Selection> {

	let Score = |Candidate:&Candidate<'_>| -> (bool, usize) {
		let Listed = Candidate.CargoFeatures.len();

		let Matched = Candidate
			.CargoFeatures
			.iter()
			.filter(|Each| Compiled(Each))
			.count();

		(Listed > 0 && Matched == Listed, Matched)
	};

	let FlavorMatches = |Candidate:&Candidate<'_>| -> bool {
		Flavor
			.map(|Each| !Each.is_empty() && Each == Candidate.Flavor)
			.unwrap_or(false)
	};

	let mut Best:Option<(usize, bool, bool, usize, bool)> = None;

	for (Index, Candidate) in Candidates.iter().enumerate() {
		let (Exact, Matched) = Score(Candidate);

		let CandidateKey = (FlavorMatches(Candidate), Exact, Matched);

		Best = match Best {
			None => {
				Some((Index, Exact, FlavorMatches(Candidate), Matched, false))
			},

			Some((
				BestIndex,

				BestExact,

				BestFlavor,

				BestMatched,

				BestAmbiguous,
			)) => {
				let BestKey = (BestFlavor, BestExact, BestMatched);

				match CandidateKey.cmp(&BestKey) {
					std::cmp::Ordering::Greater => {
						Some((
							Index,

							Exact,

							FlavorMatches(Candidate),

							Matched,

							false,
						))
					},

					std::cmp::Ordering::Equal => {
						Some((
							BestIndex,

							BestExact,

							BestFlavor,

							BestMatched,

							true,
						))
					},

					std::cmp::Ordering::Less => {
						Some((
							BestIndex,

							BestExact,

							BestFlavor,

							BestMatched,

							BestAmbiguous,
						))
					},
				}
			},
		};
	}

	Best.map(|(Index, Exact, _, _, Ambiguous)| {
		Selection { Index, Ambiguous, Exact }
	})
}
