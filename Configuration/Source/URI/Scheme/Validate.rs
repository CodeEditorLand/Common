//! # Common::URI::Scheme::Validate: scheme syntax, table and authority/path validation
//!
//! ## Contract
//!
//! - `SchemeSyntax(Value) -> bool`: RFC 3986 scheme grammar: an ASCII letter
//!   followed by letters, digits, `+`, `-` or `.`.
//! - `Table(Rows) -> Result<(), Error>`: every row has non-empty fields and
//!   capabilities, a valid exact scheme or prefix pattern, a unique symbol and
//!   scheme, at least one known origin, a reserved flag only on exact rows, and
//!   the table has exactly one `Fallback` row.
//! - `AuthorityPath(Row, Authority, Path) -> Result<(), Error>`: enforces the
//!   row's `Authority` and `PathRule`.
//!
//! ## Limits
//!
//! - `SchemeSyntax` allows a single-letter scheme because it validates names
//!   only; URI extraction (`Hosted::URL::Scheme`) still treats `C:` as a
//!   Windows drive.

/// Whether `Value` is a syntactically valid URI scheme name.
pub fn SchemeSyntax(Value:&str) -> bool {

	let mut Characters = Value.chars();

	let Some(First) = Characters.next() else {
		return false;
	};

	if !First.is_ascii_alphabetic() {
		return false;
	}

	Characters.all(|Character| {
		Character.is_ascii_alphanumeric()

			|| matches!(Character, '+' | '-' | '.')
	})
}

/// Validates the URI-scheme table.
pub fn Table(Rows:&[Row]) -> Result<(), Error> {

	let mut Symbols:BTreeSet<&str> = BTreeSet::new();

	let mut Schemes:BTreeSet<&str> = BTreeSet::new();

	let mut Fallbacks:usize = 0;

	for Each in Rows {
		for (Name, Value) in [
			("Scheme", Each.Scheme),

			("Symbol", Each.Symbol),

			("Owner", Each.Owner),

			("Docs", Each.Docs),
		] {
			if Value.trim().is_empty() {
				return Err(Error::EmptyField(format!("{Name}")));
			}
		}

		if Each.Capabilities.is_empty() {
			return Err(Error::EmptyCapabilities(Each.Symbol.to_string()));
		}

		if Each.Origins.is_empty() {
			return Err(Error::EmptyField(format!("Origins:{}", Each.Symbol)));
		}

		for OriginName in Each.Origins {
			if !Origin::Known.contains(OriginName) {
				return Err(Error::UnknownOrigin(format!(
					"{}:{}",

					Each.Symbol, OriginName
				)));
			}
		}

		if !Symbols.insert(Each.Symbol) {
			return Err(Error::DuplicateSymbol(Each.Symbol.to_string()));
		}

		match Each.Match {
			Match::Exact => {
				if !SchemeSyntax(Each.Scheme) {
					return Err(Error::InvalidScheme(Each.Scheme.to_string()));
				}
			},

			Match::Prefix => {
				let Some(Prefix) = Each.Scheme.strip_suffix('*') else {
					return Err(Error::InvalidPattern(Each.Scheme.to_string()));
				};

				let mut Characters = Prefix.chars();

				let Valid = match Characters.next() {
					Some(First) if First.is_ascii_alphabetic() => {
						Characters.all(|Character| {
							Character.is_ascii_alphanumeric()

								|| matches!(Character, '+' | '-' | '.')
						})
					},

					_ => false,
				};

				if !Valid {
					return Err(Error::InvalidPattern(Each.Scheme.to_string()));
				}
			},

			Match::Fallback => {
				if Each.Scheme != "*" {
					return Err(Error::InvalidPattern(Each.Scheme.to_string()));
				}

				Fallbacks += 1;
			},
		}

		if Each.Reserved && Each.Match != Match::Exact {
			return Err(Error::ReservedNotExact(Each.Symbol.to_string()));
		}

		if Each.Match != Match::Fallback && !Schemes.insert(Each.Scheme) {
			return Err(Error::DuplicateScheme(Each.Scheme.to_string()));
		}
	}

	if Fallbacks == 0 {
		return Err(Error::MissingFallback);
	}

	if Fallbacks > 1 {
		return Err(Error::DuplicateFallback);
	}

	Ok(())
}

use std::collections::BTreeSet;

use super::{
	Error::Enum as Error,
	Origin,
	Row::{Authority, Match, PathRule, Row},
};

/// Whether `Path` is a Windows drive path such as `C:/a` or `C:\a`.
fn IsDrivePath(Path:&str) -> bool {

	let Bytes = Path.as_bytes();

	Bytes.len() >= 3
		&& Bytes[0].is_ascii_alphabetic()

		&& Bytes[1] == b':'
		&& matches!(Bytes[2], b'/' | b'\\')
}

/// Validates one authority and path against a row's rules.
pub fn AuthorityPath(Row:&Row, Authority:&str, Path:&str) -> Result<(), Error> {

	match Row.Authority {
		Authority::Required if Authority.is_empty() => {
			return Err(Error::AuthorityRequired(Row.Scheme.to_string()));
		},

		Authority::Forbidden if !Authority.is_empty() => {
			return Err(Error::AuthorityNotAllowed(Row.Scheme.to_string()));
		},

		_ => {},
	}

	let Valid = match Row.Path {
		PathRule::Any => true,

		PathRule::Absolute => Path.starts_with('/') || IsDrivePath(Path),

		PathRule::Opaque => !Path.is_empty() && !Path.starts_with('/'),
	};

	if !Valid {
		return Err(Error::PathNotAllowed(Row.Scheme.to_string()));
	}

	Ok(())
}
