//! # IPC::TypeScriptRegistry::Compare::Aliased: compare against a mirror with declared property aliases

/// Compare one declaration table against its mirror with an explicit table of
/// consumer-local property spellings.
///
/// `Aliases` maps a Rust variant to the TypeScript property that mirrors it
/// where the two spellings legitimately differ. The alias is declared, never
/// inferred by case folding: an inferred rename would hide a real typo.
pub(crate) fn Fn(
	Mirror:&Path,

	Expected:&[(String, String)],

	Aliases:&[(&str, &str)],
) -> Outcome {
	match Hosted::Scan::File::Text(Mirror) {
		Ok(Source) => super::AliasedSource::Fn(&Source, Expected, Aliases),

		Err(Error) => {
			Outcome::NotEvaluated {
				Reason:format!("{}: {Error}", Mirror.display()),
			}
		},
	}
}

use std::path::Path;

use super::Outcome::Enum as Outcome;
