//! # Common::Test::Surface::Path_Round_Trips_Every_Builder: surface test

use Common::Surface::Identity::{Build, Classify, Kind};
use Common::Surface::Path::{Build as PathBuild, Extract, Roots};

#[test]
fn Fn() {
	for Surface in [
		"VSCodeAPI/workspace/openTextDocument",
		"ExtHostRPC/MainThreadCommandsShape",
		"ExtHostRPC/MainThreadCommandsShape/$executeCommand",
		"MainThreadRPC/MainThreadCommandsShape/$executeCommand",
		"Node/fs",
		"VSCode/vs/workbench/Foo/bar",
	] {
		let Source = PathBuild::SourceFile::Fn(Surface);

		assert_eq!(Extract::FromSource::Fn(&Source), Some(Surface));

		assert_eq!(Extract::FromFile::Fn(&Source), Some(Surface));

		let Generated = PathBuild::GeneratedFile::Fn(Surface);

		assert_eq!(Extract::FromGenerated::Fn(&Generated), Some(Surface));

		assert_eq!(Extract::FromFile::Fn(&Generated), Some(Surface));

		let Override = PathBuild::OverrideFile::Fn(Surface);

		assert_eq!(Extract::FromOverride::Fn(&Override), Some(Surface));

		assert_eq!(Extract::FromFile::Fn(&Override), Some(Surface));

		for Element in ["Mountain", "Cocoon", "Vine"] {
			let Element_Generated =
				PathBuild::ElementGeneratedFile::Fn(Element, Surface);

			assert_eq!(
				Extract::FromElementGenerated::Fn(Element, &Element_Generated),
				Some(Surface)
			);

			let Tile = PathBuild::TileID::Fn(Element, Surface);

			assert_eq!(Extract::FromTile::Fn(Element, &Tile), Some(Surface));
		}
	}

	let Rest = PathBuild::RestFile::Fn("AgentDirectories");

	assert_eq!(Extract::FromRest::Fn(&Rest), Some("AgentDirectories"));
}
