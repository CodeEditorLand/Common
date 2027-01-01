//! # Profile::Layout::Resolve: derive a path and its base from the one table
//!
//! ## Contract
//!
//! - `Relative(Entry) -> &'static str`: the relative path of the entry, read
//!   from `Table::Rows::All`; a `const fn` so every named path constant is
//!   derived at compile time with no second literal.
//! - `BaseOf(Entry) -> Base`: the root the entry's relative path is joined to.
//! - `Join(Root, Entry) -> PathBuf`: joins `Root` once with the entry's
//!   relative path; the caller passes the root matching `BaseOf`.
//! - `MUST` refuse nothing at runtime: the table validator and tests prove
//!   every `Entry` has exactly one row, so the lookup never falls through.
//!
//! ## Limits
//!
//! - Does not resolve absolute roots, create directories or check existence.

use std::path::{Path, PathBuf};

use super::{
	Row::{Base, Entry},
	Table::Rows,
};

/// Returns the table-relative path of one entry.
pub const fn Relative(Entry: Entry) -> &'static str {
	let mut Index = 0;

	while Index < Rows::All.len() {
		if Rows::All[Index].Entry as u8 == Entry as u8 {
			return Rows::All[Index].Relative;
		}

		Index += 1;
	}

	""
}

/// Returns the root the entry's relative path is joined to.
pub const fn BaseOf(Entry: Entry) -> Base {
	let mut Index = 0;

	while Index < Rows::All.len() {
		if Rows::All[Index].Entry as u8 == Entry as u8 {
			return Rows::All[Index].Base;
		}

		Index += 1;
	}

	Base::Repository
}

/// Joins `Root` once with the entry's table-relative path.
pub fn Join(Root: &Path, Entry: Entry) -> PathBuf { Root.join(Relative(Entry)) }
