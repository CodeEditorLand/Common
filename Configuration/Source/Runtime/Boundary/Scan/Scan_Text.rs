//! # Common::Boundary::Scan::Scan_Text: forbidden token scan
//!
//! ## Contract
//!
//! - `Fn(Text) -> Vec<(usize, &'static str)>`: line-numbered hits of a
//!   forbidden token in code lines; `//` comments are not facts, except inside
//!   string and char literals where `//` is ordinary code.
//! - A token matches only as a whole file-name token: the characters adjacent
//!   to the match are not identifier characters (`A-Z`, `a-z`, `0-9`, `_`),
//!   so `StorageKeys.rs` and `DebugOnceKeys.rs` are not references to
//!   `Keys.rs`.
//!
//! ## Limits
//!
//! - Line-oriented text scan; not a Rust AST.

/// Line-numbered hits of a forbidden token in code lines.
///
/// `//` comments are not facts and are skipped, except inside string and char
/// literals where `//` is ordinary code. Tokens match whole file-name tokens
/// only.
pub fn Fn(Text:&str) -> Vec<(usize, &'static str)> {
	let mut Out = Vec::new();

	for (Index, Line) in Text.lines().enumerate() {
		if Line.trim_start().starts_with("//") {
			continue;
		}

		let Code = super::Code_Of::Fn(Line);

		for Token in super::super::Rule::ForbiddenTokens::Const {
			if Contains_Token(Code, Token) {
				Out.push((Index + 1, Token));
			}
		}
	}

	Out
}

/// Whether `Token` occurs in `Code` as a whole file-name token.
fn Contains_Token(Code:&str, Token:&str) -> bool {
	let Bytes = Code.as_bytes();

	let Token_Bytes = Token.as_bytes();

	if Token_Bytes.is_empty() || Token_Bytes.len() > Bytes.len() {
		return false;
	}

	let Word = |Byte:u8| Byte.is_ascii_alphanumeric() || Byte == b'_';

	let mut Index = 0usize;

	while Index + Token_Bytes.len() <= Bytes.len() {
		if &Bytes[Index..Index + Token_Bytes.len()] == Token_Bytes {
			let Before = Index == 0 || !Word(Bytes[Index - 1]);

			let After = Token.ends_with('/')
				|| Index + Token_Bytes.len() == Bytes.len()
				|| !Word(Bytes[Index + Token_Bytes.len()]);

			if Before && After {
				return true;
			}
		}

		Index += 1;
	}

	false
}
