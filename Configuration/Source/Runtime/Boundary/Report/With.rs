//! # Common::Boundary::Report::With: build the boundary report with an optional silent-null scan

/// Builds the boundary report for `Root`; `Silent_Scan` runs the
/// `Store::Foundation::State::Discard::Scanning::Scan_Source::Fn` scan when true.
///
/// # Errors
///
/// Returns an error when `Cargo.toml` or `README.md` is unreadable or a source
/// file cannot be read or scanned.
pub fn Fn(
	Root: &Path,

	Silent_Scan: bool,
) -> Result<Summary::ReportSummaryRow, String> {
	let Configuration = Root.join("Configuration");

	let mut Summary = Summary::ReportSummaryRow::default();

	let mut Files: Vec<PathBuf> = Vec::new();

	super::super::Files::Rust_Files::Fn(
		&Configuration.join("Source"),
		&mut Files,
	);

	let Build = Configuration.join("Build.rs");

	if Build.is_file() {
		Files.push(Build);
	}

	Files.sort();

	let Own_Directories: Vec<PathBuf> = [
		Configuration.join("Source").join("Boundary"),
		Configuration.join("Source").join("Runtime").join("Boundary"),
	]
	.iter()
	.filter_map(|Directory| {
		Hosted::File::Reads::Canonical::Resolve(Directory).ok()
	})
	.collect();

	let Own_Files: Vec<PathBuf> = [
		Configuration.join("Source").join("Boundary.rs"),
		Configuration.join("Source").join("Runtime").join("Boundary.rs"),
	]
	.iter()
	.filter_map(|File| {
		Hosted::File::Reads::Canonical::Resolve(File).ok()
	})
	.collect();

	for Path in Files.iter() {
		if Hosted::File::Reads::Canonical::Resolve(Path)
			.ok()
			.is_some_and(|Item| {
				Own_Files.contains(&Item)
					|| Own_Directories
						.iter()
						.any(|Directory| Item.starts_with(Directory))
			}) {
			continue;
		}

		let Text = Hosted::Scan::File::Text(Path).map_err(|Error| {
			format!("boundary: {}: {Error}", Path.display())
		})?;

		Summary.Files_Scanned += 1;

		let Relative = Spatial::Path::Relative_Or::Fn(Root, Path);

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
				Store::Foundation::State::Discard::Scanning::Scan_Source::Fn(&Text)
					.map_err(|Error| {
						format!("boundary: {}: {Error}", Path.display())
					})?
					.Silent;
		}
	}

	let mut Research: Vec<String> = Vec::new();

	super::super::Files::Research_Files::Fn(Root, &mut Research);

	Research.sort();

	Research.dedup();

	Summary.Research_Files = Research;

	Summary.Research_Deps = super::super::Scan::Deps_Of::Fn(
		&C!((Hosted::Scan::File::Text(&Root.join("Cargo.toml"))) |> Context("boundary: Cargo.toml"))?,
	);

	for Name in ["Classification.json", "RouteState.json"] {
		if Configuration.join(Name).is_file() {
			Summary.Local_Ledgers.push(Name.to_string());
		}
	}

	Summary.Plane_Declared = C!((Hosted::Scan::File::Text(&Root.join("README.md"))) |> Context("boundary: README.md"))?
		.contains("Product plane");

	Ok(Summary)
}

use std::path::{Path, PathBuf};

use super::Summary;
