//! # Common::Boundary::Report::With: build the boundary report with an optional silent-null scan

/// Builds the boundary report for `Root`; `Silent_Scan` runs the
/// `Store::Foundation::Discard::Scan_Source::Fn` scan when true.
///
/// # Errors
///
/// Returns an error when `Cargo.toml` or `README.md` is unreadable or a source
/// file cannot be read or scanned.
pub fn Fn(Root:&Path, Silent_Scan:bool) -> Result<Summary::Struct, String> {

	let Configuration = Root.join("Configuration");

	let mut Summary = Summary::Struct::default();

	let mut Files:Vec<PathBuf> = Vec::new();

	super::super::Files::Rust_Files::Fn(
		&Configuration.join("Source"),

		&mut Files,
	);

	let Build = Configuration.join("Build.rs");

	if Build.is_file() {
		Files.push(Build);
	}

	Files.sort();

	let Own_Directories:Vec<PathBuf> = [
		Configuration.join("Source").join("Boundary"),

		Configuration.join("Source").join("Runtime").join("Boundary"),
	]
	.iter()
	.filter_map(|Directory| std::fs::canonicalize(Directory).ok())
	.collect();

	let Own_Files:Vec<PathBuf> = [
		Configuration.join("Source").join("Boundary.rs"),

		Configuration.join("Source").join("Runtime").join("Boundary.rs"),
	]
	.iter()
	.filter_map(|File| std::fs::canonicalize(File).ok())
	.collect();

	for Path in Files.iter() {
		if std::fs::canonicalize(Path).ok().is_some_and(|Item| {
			Own_Files.contains(&Item)

				|| Own_Directories
					.iter()
					.any(|Directory| Item.starts_with(Directory))
		}) {
			continue;
		}

		let Text = std::fs::read_to_string(Path).map_err(|Error| {
			format!("boundary: {}: {Error}", Path.display())
		})?;

		Summary.Files_Scanned += 1;

		let Relative = super::super::Files::Slash::Fn(
			&Path.strip_prefix(Root).unwrap_or(Path).to_string_lossy(),
		);

		for (Line, Token) in super::super::Scan::Scan_Text::Fn(&Text) {
			if super::super::Rule::TokenAllowed::Fn(&Relative, Token) {
				continue;
			}

			Summary
				.Forbidden_Refs
				.push(format!("{}:{}: {}", Relative, Line, Token));
		}

		if Path
			.strip_prefix(&Configuration)
			.ok()
			.and_then(|Rest| Rest.to_str())
			.is_some_and(|Rest| Rest.starts_with("Source"))

		{
			for (Line, Text) in super::super::Scan::Facades_Of::Fn(&Text) {
				if let Some(Root) = super::super::Rule::FacadeRoot::Fn(&Text) {
					if super::super::Rule::FacadeAllowed::Fn(&Relative, &Root) {
						continue;
					}
				}

				Summary
					.Facades
					.push(format!("{}:{}: {}", Relative, Line, Text));
			}
		}

		if Silent_Scan {
			Summary.Silent +=
				Store::Foundation::Discard::Scan_Source::Fn(&Text)
					.map_err(|Error| {
						format!("boundary: {}: {Error}", Path.display())
					})?
					.Silent;
		}
	}

	let mut Research:Vec<String> = Vec::new();

	super::super::Files::Research_Files::Fn(Root, &mut Research);

	Research.sort();

	Research.dedup();

	Summary.Research_Files = Research;

	Summary.Research_Deps = super::super::Scan::Deps_Of::Fn(
		&C!((std::fs::read_to_string(Root.join("Cargo.toml"))) |> Context("boundary: Cargo.toml"))?,
	);

	for Name in ["Classification.json", "RouteState.json"] {
		if Configuration.join(Name).is_file() {
			Summary.Local_Ledgers.push(Name.to_string());
		}
	}

	Summary.Plane_Declared = C!((std::fs::read_to_string(Root.join("README.md"))) |> Context("boundary: README.md"))?
		.contains("Product plane");

	Ok(Summary)
}

use std::path::{Path, PathBuf};

use super::Summary;
