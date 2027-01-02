//! # Common::Boundary::Files::Named_Files: collects files under `Directory` whose file name is one of `Names`

/// Collects files under `Directory` whose file name is one of `Names`.
pub fn Fn(Directory: &Path, Names: &[&str], Out: &mut Vec<String>) {
	let Skip_File = |Name: &str| !Names.contains(&Name);

	let Options = Hosted::Scan::Options::ScanOptionsRow {
		Extensions: &[],

		Suffixes: &[],

		Skip_Directories: &[],

		Skip_Directory_Prefix: &[],

		Skip_File: Some(&Skip_File),

		Excluded: &[],

		Root: None,

		Max_Bytes: None,

		Follow_Links: true,

		Refuse_Errors: false,
	};

	for Path in Hosted::Scan::Files::Fn(Directory, &Options) {
		Out.push(Spatial::Path::Slash::Fn(&Path.to_string_lossy()));
	}
}

use std::path::Path;
