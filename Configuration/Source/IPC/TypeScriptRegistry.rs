//! # IPC::TypeScriptRegistry: read the hand-maintained TS mirrors
//!
//! ## Contract
//!
//! - `ScrapeTypeScriptEntries(Source) -> Vec<(String, String)>`: scrape the
//!   `Property: "wire"` pairs out of an `export default { ... } as const`
//!   registry object.
//! - `ScrapeTypeScriptWires(Source) -> Vec<String>`: return only the wire
//!   strings from the same scan.
//! - `Compare(Mirror, Expected) -> Outcome`: compare a declaration table
//!   against its TypeScript mirror by property and wire string.
//! - `CompareAliased(Mirror, Expected, Aliases) -> Outcome`: the same
//!   comparison with declared consumer-local property spellings.
//! - `CompareSource(Source, Expected) -> Outcome`: compare against TypeScript
//!   source already in hand.
//! - `CompareAliasedSource(Source, Expected, Aliases) -> Outcome`: compare
//!   against source already in hand, honouring declared aliases.
//! - `MUST NOT` report a read failure as agreement: an unreadable mirror is
//!   `Outcome::NotEvaluated`, never `Outcome::Agree`.
//! - Refuses a comment as a table entry: comments are stripped before the scan,
//!   so quoted wire strings in prose are not counted (mechanism:
//!   `StripTypeScriptComments`).
//! - Refuses a phantom entry from the type tail: the `as const` suffix is cut
//!   before the body is read (mechanism: `RegistryBody`).
//! - Refuses a set-only comparison: `Compare` checks the property pairing, not
//!   membership alone (mechanism: `BBTreeMap` lookup by property).
//! - Refuses a duplicate property on either side: it is reported in
//!   `Drift::Mismatched` rather than collapsed (mechanism: `BBTreeMap::insert`
//!   result).
//!
//! ## Limits
//!
//! - The scanner only reads an unquoted ASCII identifier key followed by a
//!   double-quoted wire string; a spread or computed key is skipped.
//! - Only the first `export default` object is read; nothing beyond `as const`
//!   is examined.
//! - Test-only: `IPC` declares this module behind `#[cfg(test)]`.
//!
//! Because: `Channel.ts` and `SkyEvent.ts` both mirror a Rust enum one wire
//! string at a time, so one reader keeps the two parity guards from drifting
//! apart.
//!
//! Implementation detail: `StripTypeScriptComments` is read only by
//! `RegistryBody`, which is read only by `ScrapeTypeScriptEntries`, so both
//! live here rather than at their own addresses.

use std::path::Path;

use bbtree::unsync::BBTreeMap;

/// Remove `//` line comments and `/* ... */` block comments from TypeScript
/// source while leaving quoted, single-quoted and template literals untouched.
///
/// Both registry mirrors carry prose that quotes wire strings - a banner
/// explaining that a retired channel was replaced, for example. A naive
/// literal search over the raw file would count those quotes as live entries,
/// so the scraper below must never see a comment.
fn StripTypeScriptComments(Source:&str) -> String {

	#[derive(Clone, Copy, PartialEq)]
	enum Mode {
		Code,

		Line,

		Block,

		Double,

		Single,

		Template,
	}

	let mut Out = String::with_capacity(Source.len());

	let mut Characters = Source.chars().peekable();

	let mut State = Mode::Code;

	while let Some(Character) = Characters.next() {
		match State {
			Mode::Code => {
				if Character == '/' && Characters.peek() == Some(&'/') {
					Characters.next();

					State = Mode::Line;
				} else if Character == '/' && Characters.peek() == Some(&'*') {
					Characters.next();

					State = Mode::Block;
				} else {
					State = match Character {
						'"' => Mode::Double,

						'\'' => Mode::Single,

						'`' => Mode::Template,

						_ => Mode::Code,
					};

					Out.push(Character);
				}
			},

			Mode::Line => {
				if Character == '\n' {
					Out.push('\n');

					State = Mode::Code;
				}
			},

			Mode::Block => {
				if Character == '*' && Characters.peek() == Some(&'/') {
					Characters.next();

					State = Mode::Code;
				} else if Character == '\n' {
					// Keep line structure so diagnostics stay readable.
					Out.push('\n');
				}
			},

			Mode::Double | Mode::Single | Mode::Template => {
				Out.push(Character);

				if Character == '\\' {
					match Characters.next() {
						Some(Escaped) => {
							Out.push(Escaped);
						},

						None => {},
					}
				} else if (State == Mode::Double && Character == '"')

					|| (State == Mode::Single && Character == '\'')

					|| (State == Mode::Template && Character == '`')

				{
					State = Mode::Code;
				}
			},
		}
	}

	Out
}

/// The `export default { ... }` body, with the `as const` type tail cut.
fn RegistryBody(Source:&str) -> Option<String> {

	let Stripped = StripTypeScriptComments(Source);

	let Start = Stripped.find("export default")?;

	let End = Stripped[Start..]
		.find("as const")
		.map(|Offset| Start + Offset)
		.unwrap_or(Stripped.len());

	Some(Stripped[Start..End].to_string())
}

/// Scrape the `Property: "wire"` pairs out of a TS registry object.
///
/// The scanner reads one identifier, a colon, and one double-quoted literal.
/// Anything else - the `export default {` header, a spread, a computed key -
/// is skipped rather than guessed. Keys and wire strings are ASCII by
/// construction, so the byte-wise scan cannot split a character.
pub(crate) fn ScrapeTypeScriptEntries(Source:&str) -> Vec<(String, String)> {

	let Body = C!(Take_Some_Or(RegistryBody(Source), Value, return Vec::new()));

	let Bytes = Body.as_bytes();

	let mut Entries:Vec<(String, String)> = Vec::new();

	let mut Index = 0usize;

	while Index < Bytes.len() {
		if !(Bytes[Index].is_ascii_alphabetic() || Bytes[Index] == b'_') {
			Index += 1;

			continue;
		}

		let KeyStart = Index;

		while Index < Bytes.len()

			&& (Bytes[Index].is_ascii_alphanumeric() || Bytes[Index] == b'_')

		{
			Index += 1;
		}

		let Key = &Body[KeyStart..Index];

		while Index < Bytes.len() && Bytes[Index].is_ascii_whitespace() {
			Index += 1;
		}

		if Index >= Bytes.len() || Bytes[Index] != b':' {
			continue;
		}

		Index += 1;

		while Index < Bytes.len() && Bytes[Index].is_ascii_whitespace() {
			Index += 1;
		}

		if Index >= Bytes.len() || Bytes[Index] != b'"' {
			continue;
		}

		Index += 1;

		let mut Wire = String::new();

		while Index < Bytes.len() {
			match Bytes[Index] {
				b'\\' => {
					Index += 1;

					if Index < Bytes.len() {
						Wire.push(Bytes[Index] as char);

						Index += 1;
					}
				},

				b'"' => {
					Index += 1;

					break;
				},

				Byte => {
					Wire.push(Byte as char);

					Index += 1;
				},
			}
		}

		Entries.push((Key.to_string(), Wire));
	}

	Entries
}

/// Scrape the wire strings out of a TS registry object.
///
/// Kept as the narrow reader used by the IPC parity tests; `Compare` reads the
/// property pairing through `ScrapeTypeScriptEntries`.
pub(crate) fn ScrapeTypeScriptWires(Source:&str) -> Vec<String> {

	C!(Mapped_Into(ScrapeTypeScriptEntries(Source), |(_, Wire)| Wire))
}

/// Why a mirror and its declaration disagree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Drift {

	/// Variants the Rust table declares that the mirror lacks.
	pub OnlyInRust:Vec<String>,

	/// Mirror properties the Rust table does not declare.
	pub OnlyInTypeScript:Vec<String>,

	/// Properties present on both sides with different wire strings, or
	/// declared twice on one side: `(Property, Rust, TypeScript)`.
	pub Mismatched:Vec<(String, String, String)>,
}

/// The result of comparing a declaration against a mirror.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Outcome {

	/// Every variant and its wire string agree.
	Agree,

	/// The mirror was read and disagrees.
	Drift(Drift),

	/// The mirror could not be read. This is not agreement: a build that never
	/// saw the consumer cannot claim the cross-language check passed.
	NotEvaluated { Reason:String },
}

/// Compare one declaration table against its TypeScript mirror.
///
/// `Expected` is the declaration's `(Variant, Wire)` pairs in source order. A
/// duplicate property on either side is reported as a mismatch rather than
/// silently collapsed.
pub(crate) fn Compare(Mirror:&Path, Expected:&[(String, String)]) -> Outcome {

	CompareAliased(Mirror, Expected, &[])
}

/// Compare one declaration table against its mirror with an explicit table of
/// consumer-local property spellings.
///
/// `Aliases` maps a Rust variant to the TypeScript property that mirrors it
/// where the two spellings legitimately differ. The alias is declared, never
/// inferred by case folding: an inferred rename would hide a real typo.
pub(crate) fn CompareAliased(
	Mirror:&Path,

	Expected:&[(String, String)],

	Aliases:&[(&str, &str)],
) -> Outcome {

	match std::fs::read_to_string(Mirror) {
		Ok(Source) => CompareAliasedSource(&Source, Expected, Aliases),

		Err(Error) => {
			Outcome::NotEvaluated {
				Reason:format!("{}: {Error}", Mirror.display()),
			}
		},
	}
}

/// Compare one declaration table against TypeScript source already in hand.
pub(crate) fn CompareSource(
	Source:&str,

	Expected:&[(String, String)],
) -> Outcome {

	CompareAliasedSource(Source, Expected, &[])
}

/// Compare against TypeScript source, honouring declared spelling aliases.
pub(crate) fn CompareAliasedSource(
	Source:&str,

	Expected:&[(String, String)],

	Aliases:&[(&str, &str)],
) -> Outcome {

	let Actual = ScrapeTypeScriptEntries(Source);

	let mut Declared:BBTreeMap<&str, &str> = BBTreeMap::new();

	let mut DeclaredTwice:Vec<String> = Vec::new();

	for (Variant, Wire) in Expected {
		if Declared.insert(Variant.as_str(), Wire.as_str()).is_some() {
			DeclaredTwice.push(Variant.clone());
		}
	}

	let mut Mirrored:BBTreeMap<&str, &str> = BBTreeMap::new();

	let mut MirroredTwice:Vec<String> = Vec::new();

	for (Property, Wire) in &Actual {
		if Mirrored.insert(Property.as_str(), Wire.as_str()).is_some() {
			MirroredTwice.push(Property.clone());
		}
	}

	let mut Consumed:BBTreeMap<&str, ()> = BBTreeMap::new();

	let mut OnlyInRust:Vec<String> = Vec::new();

	let mut Mismatched:Vec<(String, String, String)> = Vec::new();

	for (Variant, RustWire) in &Declared {
		let Name = Aliases
			.iter()
			.find(|(Rust, _)| Rust == Variant)
			.map(|(_, TypeScript)| *TypeScript)
			.unwrap_or(Variant);

		match Mirrored.get(Name) {
			Some(TypeScriptWire) => {
				Consumed.insert(Name, ());

				match RustWire == TypeScriptWire {
					true => {},

					false => {
						Mismatched.push((
							(*Variant).to_string(),

							(*RustWire).to_string(),

							(*TypeScriptWire).to_string(),
						));
					},
				}
			},

			None => OnlyInRust.push((*Variant).to_string()),
		}
	}

	let OnlyInTypeScript:Vec<String> = Mirrored
		.keys()
		.filter(|Key| !Consumed.contains_key(*Key))
		.map(|Key| (*Key).to_string())
		.collect();

	for Property in DeclaredTwice {
		Mismatched.push((
			Property,

			"<duplicate>".to_string(),

			"<duplicate>".to_string(),
		));
	}

	for Property in MirroredTwice {
		Mismatched.push((
			Property,

			"<duplicate>".to_string(),

			"<duplicate>".to_string(),
		));
	}

	match OnlyInRust.is_empty()

		&& OnlyInTypeScript.is_empty()

		&& Mismatched.is_empty()

	{
		true => Outcome::Agree,

		false => {
			Outcome::Drift(Drift { Mismatched, OnlyInRust, OnlyInTypeScript })
		},
	}
}
