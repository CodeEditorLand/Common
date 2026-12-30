//! # Common::Boundary::Files::Named_Files: collects files under `Directory` whose file name is one of `Names`

/// Collects files under `Directory` whose file name is one of `Names`.
pub fn Fn(Directory:&Path, Names:&[&str], Out:&mut Vec<String>) {

	let Ok(Entries) = std::fs::read_dir(Directory) else {
		return;
	};

	for Entry in Entries.flatten() {
		let Path = Entry.path();

		if Path.is_dir() {
			self::Fn(&Path, Names, Out);

			continue;
		}

		if Names.contains(
			&Path
				.file_name()
				.and_then(|Item| Item.to_str())
				.unwrap_or("")
				.to_string()
				.as_str(),
		) {
			Out.push(super::Slash::Fn(&Path.to_string_lossy()));
		}
	}
}

use std::path::Path;
