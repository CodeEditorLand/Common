//! # Common::Test::Surface::Path_Builders_Spell_The_Trees: surface test

#[test]
fn Fn() {

	let Surface = "VSCodeAPI/workspace/openTextDocument";

	assert_eq!(
		PathBuild::SourceFile::Fn(Surface),

		"Configuration/Source/VSCodeAPI/workspace/openTextDocument.rs"
	);

	assert_eq!(
		PathBuild::RestFile::Fn("AgentDirectories"),

		"Configuration/Generated/Rest/AgentDirectories.rs"
	);

	assert_eq!(
		PathBuild::TileID::Fn("Mountain", Surface),

		"Mountain/VSCodeAPI/workspace/openTextDocument"
	);
}

use Common::Surface::Path::Build as PathBuild;
