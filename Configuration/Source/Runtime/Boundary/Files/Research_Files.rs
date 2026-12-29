//! # Common::Boundary::Files::Research_Files: collects research-named files under the product trees

/// Collects research-named files (`Keys.json`, `Keys.rs`) under `Root`'s
/// `Configuration` and `Source` trees, excluding product source modules
/// (`Configuration/Source/**/Keys.rs`) and product-owned allowed paths
/// (`Rule::TokenAllowed`).
pub fn Fn(Root:&Path, Out:&mut Vec<String>) {
	let Configuration = Root.join("Configuration");

	let mut Found:Vec<String> = Vec::new();

	super::Named_Files::Fn(
		&Configuration,
		&["Keys.json", "Keys.rs"],
		&mut Found,
	);

	super::Named_Files::Fn(
		&Root.join("Source"),
		&["Keys.json", "Keys.rs"],
		&mut Found,
	);

	for Item in Found {
		let Path = PathBuf::from(&Item);

		let Relative = super::Slash::Fn(
			&Path.strip_prefix(Root).unwrap_or(&Path).to_string_lossy(),
		);

		let Name = Path
			.file_name()
			.and_then(|Name| Name.to_str())
			.unwrap_or("");

		let Product_Source =
			Name == "Keys.rs" && Relative.starts_with("Configuration/Source/");

		if Product_Source
			|| super::super::Rule::TokenAllowed::Fn(&Relative, Name)
		{
			continue;
		}

		Out.push(Item);
	}
}

use std::path::{Path, PathBuf};
