//! # Common::Test::Boundary::Research_Files_Exclude_Product_Source_And_Allowed_Paths: research files exclude product source and allowed paths

#[test]
fn Fn() {
	let Root = Scratch::Dir::Fn("Common-Boundary-Research", "tree");

	for Relative in [
		"Configuration/Source/Module/Keys.rs",
		"Configuration/Source/Module/Keys.json",
		"Configuration/Generated/Fact/Keys.rs",
		"Configuration/Keys.rs",
		"Source/Keys.rs",
	] {
		let Path = Root.join(Relative);

		std::fs::create_dir_all(Path.parent().unwrap()).expect("parent dir");

		std::fs::write(&Path, "pub const K:&str = \"\";\n").expect("write");
	}

	let mut Out: Vec<String> = Vec::new();

	Common::Boundary::Files::Research_Files::Fn(&Root, &mut Out);

	Out.sort();

	let Root_Slash = Root.to_string_lossy().replace('\\', "/");

	let Relative: Vec<String> = Out
		.iter()
		.map(|Item| {
			Item.strip_prefix(Root_Slash.as_str())
				.unwrap_or(Item.as_str())
				.to_string()
		})
		.collect();

	assert_eq!(
		Relative,
		vec![
			"Configuration/Keys.rs".to_string(),
			"Configuration/Source/Module/Keys.json".to_string(),
			"Source/Keys.rs".to_string(),
		]
	);

	Scratch::Clean::Fn(&Root);
}

use TestSupport::Scratch;
