//! # IPC::TypeScriptRegistry::Scan::StripComments: remove TypeScript comments while leaving literals untouched

/// Remove `//` line comments and `/* ... */` block comments from TypeScript
/// source while leaving quoted, single-quoted and template literals untouched.
///
/// Both registry mirrors carry prose that quotes wire strings - a banner
/// explaining that a retired channel was replaced, for example. A naive
/// literal search over the raw file would count those quotes as live entries,
/// so the scraper below must never see a comment.
pub(super) fn Fn(Source:&str) -> String {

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
