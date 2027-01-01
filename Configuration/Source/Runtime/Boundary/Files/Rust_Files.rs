//! # Common::Boundary::Files::Rust_Files: collects every `*.rs` under `Directory`, sorted

/// Collects every `*.rs` under `Directory`, sorted.
pub fn Fn(Directory: &Path, Out: &mut Vec<PathBuf>) {
	let Options = Hosted::Scan::Options::ScanOptionsRow {
		Extensions: &["rs"],

		Suffixes: &[],

		Skip_Directories: &[],

		Skip_Directory_Prefix: &[],

		Skip_File: None,

		Excluded: &[],

		Root: None,

		Max_Bytes: None,

		Follow_Links: true,

		Refuse_Errors: false,
	};

	let mut Found = Hosted::Scan::Files::Fn(Directory, &Options);

	Found.sort();

	Out.extend(Found);
}

use std::path::{Path, PathBuf};
