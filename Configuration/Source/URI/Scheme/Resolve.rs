//! # Common::URI::Scheme::Resolve: resolve one URI text against the registry
//!
//! ## Contract
//!
//! - `Resolved`: `Scheme`, `Authority`, `Path`, the matched `Row`, the
//!   requested `Origin` and `OriginAllowed`.
//! - `Fn(Text, Origin) -> Result<Resolved, Error>`: extracts the scheme
//!   (`Extract::Fn`), resolves the row (`Find::Fn`), splits authority/path
//!   after the scheme colon, validates the row's authority/path rule
//!   (`Validate::AuthorityPath`) and reports whether the origin may use it.
//!
//! ## Limits
//!
//! - Query and fragment stay attached to `Path`; authority/path rules only
//!   inspect the leading shape.
//! - The split is syntactic: a `//` prefix introduces an authority, otherwise
//!   the rest is an opaque or absolute path.

/// One URI resolved against the scheme registry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolved {
	/// Lowercased scheme.
	pub Scheme: String,

	/// Authority text between `//` and the next `/`.
	pub Authority: String,

	/// Remaining path, query and fragment text.
	pub Path: String,

	/// Matched registry row.
	pub Row: &'static Row,

	/// Requested ingress origin.
	pub Origin: String,

	/// Whether the matched row allows the ingress origin.
	pub OriginAllowed: bool,
}

/// Resolves one URI text against the registry.
pub fn Fn(Text: &str, Origin: &str) -> Result<Resolved, Error> {
	let Scheme =
		Extract::Fn(Text).ok_or_else(|| Error::InvalidURI(Text.to_string()))?;

	let Row = Find::Fn(&Scheme);

	let (Authority, Path) = Split(Text);

	Validate::AuthorityPath(Row, &Authority, &Path)?;

	let OriginAllowed = Row.Origins.iter().any(|Each| *Each == Origin);

	Ok(Resolved {
		Scheme,
		Authority,
		Path,
		Row,
		Origin: Origin.to_string(),
		OriginAllowed,
	})
}

/// Splits URI text after the first colon into authority and path.
fn Split(Text: &str) -> (String, String) {
	let Trimmed = Text.trim();

	let Rest = match Trimmed.find(':') {
		Some(Index) => &Trimmed[Index + 1..],

		None => "",
	};

	if let Some(After) = Rest.strip_prefix("//") {
		match After.find('/') {
			Some(Index) => {
				(After[..Index].to_string(), After[Index..].to_string())
			},

			None => (After.to_string(), String::new()),
		}
	} else {
		(String::new(), Rest.to_string())
	}
}

use super::{
	Error::SchemeErrorEnum as Error,
	Extract,
	Find,
	Row::Row,
	Validate,
};
