//! # Common::Test::Surface::Path_Builders_Spell_The_Trees: surface test

#[test]
fn Fn() {

	let Surface = "VSCodeAPI/workspace/openTextDocument";

	assert_eq!(
		PathBuild::SourceFile::Fn(Surface),

		"Configuration/Source/VSCodeAPI/workspace/openTextDocument.rs"
	);

	assert_eq!(
		PathBuild::GeneratedFile::Fn(Surface),

		"Configuration/Generated/Water/VSCodeAPI/workspace/openTextDocument.rs"
	);

	assert_eq!(
		PathBuild::OverrideFile::Fn(Surface),

		"Configuration/Override/Water/VSCodeAPI/workspace/openTextDocument.rs"
	);

	assert_eq!(
		PathBuild::RestFile::Fn("AgentDirectories"),

		"Configuration/Generated/Rest/AgentDirectories.rs"
	);

	assert_eq!(
		PathBuild::ElementGeneratedFile::Fn("Mountain", "Surfaces"),

		"Configuration/Generated/Water/Surfaces.rs"
	);

	assert_eq!(
		PathBuild::ElementGeneratedFile::Fn("Cocoon", "MainContext"),

		"Configuration/Generated/MainContext.rs"
	);

	assert_eq!(
		PathBuild::ElementGeneratedFile::Fn("Vine", "RPC"),

		"Configuration/Generated/RPC.rs"
	);

	assert_eq!(
		PathBuild::Module::Fn(Surface),

		"VSCodeAPI_workspace_openTextDocument"
	);

	assert_eq!(
		PathBuild::TileID::Fn("Mountain", Surface),

		"Mountain/VSCodeAPI/workspace/openTextDocument"
	);
}

use Common::Surface::{
	Identity::{Build, Classify, Kind},
	Path::{Build as PathBuild, Extract, Roots},
};
