//! # Common::Test::Surface::Path_Round_Trips_Every_Builder: surface test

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

		for Element in ["Mountain", "Cocoon", "Vine"] {
			let Tile = PathBuild::TileID::Fn(Element, Surface);

			assert_eq!(Extract::FromTile::Fn(Element, &Tile), Some(Surface));
		}
	}

	assert_eq!(
		Extract::FromRest::Fn(&PathBuild::RestFile::Fn("AgentDirectories")),

		Some("AgentDirectories")
	);
}

use Common::Surface::Path::{Build as PathBuild, Extract};
