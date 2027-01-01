//! # Profile::Layout::Validate: validate the one typed path-layout table
//!
//! ## Contract
//!
//! - `Fn() -> Result<(), String>`: returns `Ok(())` when
//!   - `Table::Rows::All` and `Entry::All` have the same length and every
//!     `Entry` appears exactly once,
//!   - every relative path is non-empty, forward-slash separated, has no
//!     leading or trailing slash, no backslash and no `.` or `..` segment,
//!   - every row's `Base` matches its `Category` and entry: `Build`, `Manifest`
//!     and `TestOutput` rows are `Repository`-relative, `Runtime` rows are
//!     `AppData`-relative, `Storage` rows are `AppData`-relative except the
//!     `User` leaf entries, the workspace memento file and the home data
//!     directory.
//! - `MUST` name the offending entry and reason in the error string.
//!
//! ## Limits
//!
//! - Does not touch the filesystem; proves table integrity only.

use super::{
	Row::{Base, Category, Entry, Row},
	Table::Rows,
};

/// Validates the one path-layout table.
pub fn Fn() -> Result<(), String> {

	if Rows::All.len() != Entry::All.len() {
		return Err(format!(
			"path layout: {} rows for {} entries",

			Rows::All.len(),

			Entry::All.len()
		));
	}

	for Each in Entry::All {
		let mut Count = 0;

		for Row in Rows::All {
			if Row.Entry as u8 == *Each as u8 {
				Count += 1;
			}
		}

		if Count != 1 {
			return Err(format!(
				"path layout: entry {} has {} rows, expected 1",

				Each.Key(),

				Count
			));
		}
	}

	for Row in Rows::All {
		Validate_Relative(Row)?;

		Validate_Base(Row)?;
	}

	Ok(())
}

/// Validates one relative path fragment.
fn Validate_Relative(Row:&Row) -> Result<(), String> {

	let Relative = Row.Relative;

	if Relative.is_empty() {
		return Err(format!("path layout: {} is empty", Row.Entry.Key()));
	}

	if Relative.starts_with('/') || Relative.starts_with('\\') {
		return Err(format!(
			"path layout: {} is absolute ('{}')",

			Row.Entry.Key(),

			Relative
		));
	}

	if Relative.ends_with('/') {
		return Err(format!(
			"path layout: {} has a trailing slash ('{}')",

			Row.Entry.Key(),

			Relative
		));
	}

	if Relative.contains('\\') {
		return Err(format!(
			"path layout: {} uses a backslash ('{}')",

			Row.Entry.Key(),

			Relative
		));
	}

	for Segment in Relative.split('/') {
		if Segment.is_empty() || Segment == "." || Segment == ".." {
			return Err(format!(
				"path layout: {} has an unclean segment ('{}')",

				Row.Entry.Key(),

				Relative
			));
		}
	}

	Ok(())
}

/// Validates the row's base against its category and entry.
fn Validate_Base(Row:&Row) -> Result<(), String> {

	let Expected = match Row.Category {
		Category::Build | Category::Manifest | Category::TestOutput => {
			Base::Repository
		},

		Category::Runtime => Base::AppData,

		Category::Storage => {
			match Row.Entry {
				Entry::KeybindingsLeaf
				| Entry::GlobalStorageLeaf
				| Entry::WorkspaceStorageLeaf => Base::User,

				Entry::WorkspaceStorageFile => Base::WorkspaceStorage,

				Entry::HomeDataDirectory => Base::Home,

				_ => Base::AppData,
			}
		},
	};

	if Row.Base as u8 != Expected as u8 {
		return Err(format!(
			"path layout: {} is {}-based, expected {}-based for {:?}",

			Row.Entry.Key(),

			Row.Base.Key(),

			Expected.Key(),

			Row.Category
		));
	}

	Ok(())
}
