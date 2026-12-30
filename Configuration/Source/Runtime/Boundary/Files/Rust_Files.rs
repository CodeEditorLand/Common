//! # Common::Boundary::Files::Rust_Files: collects every `*.rs` under `Directory`, sorted

/// Collects every `*.rs` under `Directory`, sorted.
pub fn Fn(Directory:&Path, Out:&mut Vec<PathBuf>) {

	let Ok(Entries) = std::fs::read_dir(Directory) else {
		return;
	};

	let mut Paths:Vec<PathBuf> =
		Entries.flatten().map(|Entry| Entry.path()).collect();

	Paths.sort();

	let mut Found:Vec<PathBuf> = Vec::new();

	for Path in Paths {
		if Path.is_dir() {
			self::Fn(&Path, &mut Found);
		} else if Path.extension().and_then(|Item| Item.to_str()) == Some("rs")

		{
			Found.push(Path);
		}
	}

	Found.sort();

	Out.extend(Found);
}

use std::path::{Path, PathBuf};
