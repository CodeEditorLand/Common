//! # IPC::TypeScriptRegistry: read the hand-maintained TS mirrors
//!
//! ## What this is
//!
//! Scrapes the wire strings out of `Channel.ts` and `SkyEvent.ts`, both
//! `export default { ... } as const satisfies ...` objects that mirror a Rust
//! enum one wire string at a time. The parity tests read those objects, so one
//! implementation lives here and the two guards cannot drift apart in how they
//! read TypeScript.
//!
//! ## What it refuses
//!
//! - A comment as a table entry: the file headers, section banners and doc
//!   examples quote wire strings inside comments, and a naive literal search
//!   would count those quotes as live entries.
//! - A phantom entry from the type tail: `as const satisfies ...` is cut before
//!   the body is read.
//!
//! Test-only: `IPC` declares this module behind `#[cfg(test)]`.
//!
//! Implementation detail: `StripTypeScriptComments` is read by
//! `ScrapeTypeScriptWires` alone, so it lives here rather than at its own
//! address.

/// Remove `//` line comments and `/* ... */` block comments from TypeScript
/// source while leaving string literals untouched.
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

/// Scrape the wire strings out of a TS registry object.
///
/// Two narrowings keep phantom entries out:
///
/// 1. comments are stripped first (`StripTypeScriptComments`), so a
///    commented-out entry or a quoted doc example contributes nothing;
/// 2. only double-quoted literals inside the `export default { ... }` body are
///    read, so the file header prose is out of scope too.
pub(crate) fn ScrapeTypeScriptWires(Source:&str) -> Vec<String> {
	let Stripped = StripTypeScriptComments(Source);

	let Start = match Stripped.find("export default") {
		Some(Offset) => Offset,

		None => return Vec::new(),
	};

	// Cut the `as const satisfies ...` tail: it is a type expression, not
	// part of the registry table.
	let End = Stripped[Start..]
		.find("as const")
		.map(|Offset| Start + Offset)
		.unwrap_or(Stripped.len());

	let Body = &Stripped[Start..End];

	let mut Wires = Vec::new();

	let mut Buffer = String::new();

	let mut InString = false;

	let mut Escaped = false;

	for Character in Body.chars() {
		if InString {
			if Escaped {
				Buffer.push(Character);

				Escaped = false;
			} else if Character == '\\' {
				Escaped = true;
			} else if Character == '"' {
				InString = false;

				Wires.push(::std::mem::take(&mut Buffer));
			} else {
				Buffer.push(Character);
			}
		} else if Character == '"' {
			InString = true;

			Buffer.clear();
		}
	}

	Wires
}
