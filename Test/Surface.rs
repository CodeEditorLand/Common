//! # Common::Test::Surface: surface identity and path round-trip tests
//!
//! ## Contract
//!
//! - `Identity_*` tests: `Common::Surface::Identity::Check`, `Classify` and
//!   `Valid` accept every grammar family, the constructors round-trip through
//!   `Check`, and malformed known-prefix ids refuse.
//! - `Path_*` tests: every builder round-trips through its `From*` extractor,
//!   index files are refused where documented, and tile ids round-trip.
//! - `MUST` fail when a family classifies differently from its grammar or a
//!   builder/extractor pair drifts (mechanism: `assert_eq!`).
//!
//! ## Limits
//!
//! - Pure string tests: no filesystem access and no upstream symbol check.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use Common::Surface::{Identity, Path};

#[test]
fn Identity_Classifies_Known_Families() {
	assert_eq!(
		Identity::Classify("VSCodeAPI/workspace/openTextDocument"),
		Identity::Kind::VSCodeAPI
	);

	assert_eq!(
		Identity::Classify("ExtHostRPC/MainThreadCommandsShape"),
		Identity::Kind::ExtHostRPC
	);

	assert_eq!(
		Identity::Classify(
			"MainThreadRPC/MainThreadCommandsShape/$executeCommand"
		),
		Identity::Kind::MainThreadRPC
	);

	assert_eq!(Identity::Classify("Node/fs"), Identity::Kind::Node);

	assert_eq!(
		Identity::Classify("VSCode/vs/workbench/Foo/bar"),
		Identity::Kind::VSCode
	);

	assert_eq!(Identity::Classify("Other/fetchTasks"), Identity::Kind::Other);
}

#[test]
fn Identity_Checks_And_Validates() {
	assert_eq!(
		Identity::Check("VSCodeAPI/workspace/openTextDocument"),
		Ok(Identity::Kind::VSCodeAPI)
	);

	assert_eq!(
		Identity::Check("ExtHostRPC/MainThreadCommandsShape"),
		Ok(Identity::Kind::ExtHostRPC)
	);

	assert_eq!(
		Identity::Check("ExtHostRPC/MainThreadCommandsShape/$executeCommand"),
		Ok(Identity::Kind::ExtHostRPC)
	);

	assert_eq!(
		Identity::Check("MainThreadRPC/MainThreadCommandsShape"),
		Ok(Identity::Kind::MainThreadRPC)
	);

	assert_eq!(
		Identity::Check(
			"MainThreadRPC/MainThreadCommandsShape/$executeCommand"
		),
		Ok(Identity::Kind::MainThreadRPC)
	);

	assert_eq!(
		Identity::Check("Node/worker_threads"),
		Ok(Identity::Kind::Node)
	);

	assert_eq!(
		Identity::Check(
			"VSCode/vs/workbench/services/extHost/ExtHost/activate"
		),
		Ok(Identity::Kind::VSCode)
	);

	assert_eq!(Identity::Check("Other/fetchTasks"), Ok(Identity::Kind::Other));

	assert!(Identity::Check("").is_err());

	assert!(Identity::Check("VSCodeAPI/workspace").is_err());

	assert!(
		Identity::Check("VSCodeAPI/workspace/openTextDocument/extra").is_err()
	);

	assert!(Identity::Check("ExtHostRPC/MainThreadCommandsShape/$").is_err());

	assert!(Identity::Check("MainThreadRPC/Shape/$method/extra").is_err());

	assert!(Identity::Check("Node/").is_err());

	assert!(Identity::Check("Node/fs/promises").is_err());

	assert!(Identity::Check("VSCode/only/two").is_err());

	assert!(Identity::Check("VSCode/vs/workbench/Foo/").is_err());

	assert!(Identity::Check("Other/has space").is_err());

	assert!(Identity::Valid("Other/fetchTasks"));

	assert!(!Identity::Valid(""));
}

#[test]
fn Identity_Constructors_Round_Trip() {
	let API = Identity::VSCodeAPI("workspace", "openTextDocument");

	assert_eq!(API, "VSCodeAPI/workspace/openTextDocument");

	assert_eq!(Identity::Check(&API), Ok(Identity::Kind::VSCodeAPI));

	let Shape = Identity::ExtHostRPC("MainThreadCommandsShape", None);

	assert_eq!(Shape, "ExtHostRPC/MainThreadCommandsShape");

	assert_eq!(Identity::Check(&Shape), Ok(Identity::Kind::ExtHostRPC));

	let Method =
		Identity::ExtHostRPC("MainThreadCommandsShape", Some("executeCommand"));

	assert_eq!(Method, "ExtHostRPC/MainThreadCommandsShape/$executeCommand");

	assert_eq!(Identity::Check(&Method), Ok(Identity::Kind::ExtHostRPC));

	let Main = Identity::MainThreadRPC("MainThreadCommandsShape", None);

	assert_eq!(Main, "MainThreadRPC/MainThreadCommandsShape");

	assert_eq!(Identity::Check(&Main), Ok(Identity::Kind::MainThreadRPC));

	let Main_Method = Identity::MainThreadRPC(
		"MainThreadCommandsShape",
		Some("executeCommand"),
	);

	assert_eq!(
		Main_Method,
		"MainThreadRPC/MainThreadCommandsShape/$executeCommand"
	);

	assert_eq!(
		Identity::Check(&Main_Method),
		Ok(Identity::Kind::MainThreadRPC)
	);

	let Node = Identity::Node("fs");

	assert_eq!(Node, "Node/fs");

	assert_eq!(Identity::Check(&Node), Ok(Identity::Kind::Node));

	let Module = Identity::VSCode(
		"vs/workbench/services/extHostExtensionService",
		"ExtHostExtensionService",
		"activate",
	);

	assert_eq!(
		Module,
		"VSCode/vs/workbench/services/extHostExtensionService/ExtHostExtensionService/activate"
	);

	assert_eq!(Identity::Check(&Module), Ok(Identity::Kind::VSCode));
}

#[test]
fn Path_Roots_Are_The_Single_Spelling() {
	assert_eq!(Path::Root, "Configuration");

	assert_eq!(Path::SourceRoot, "Configuration/Source");

	assert_eq!(Path::GeneratedRoot, "Configuration/Generated");

	assert_eq!(Path::WaterGeneratedRoot, "Configuration/Generated/Water");

	assert_eq!(Path::WaterOverrideRoot, "Configuration/Override/Water");

	assert_eq!(Path::RestGeneratedRoot, "Configuration/Generated/Rest");
}

#[test]
fn Path_Builders_Spell_The_Trees() {
	let Surface = "VSCodeAPI/workspace/openTextDocument";

	assert_eq!(
		Path::SourceFile(Surface),
		"Configuration/Source/VSCodeAPI/workspace/openTextDocument.rs"
	);

	assert_eq!(
		Path::GeneratedFile(Surface),
		"Configuration/Generated/Water/VSCodeAPI/workspace/openTextDocument.rs"
	);

	assert_eq!(
		Path::OverrideFile(Surface),
		"Configuration/Override/Water/VSCodeAPI/workspace/openTextDocument.rs"
	);

	assert_eq!(
		Path::RestFile("AgentDirectories"),
		"Configuration/Generated/Rest/AgentDirectories.rs"
	);

	assert_eq!(
		Path::ElementGeneratedFile("Mountain", "Surfaces"),
		"Configuration/Generated/Water/Surfaces.rs"
	);

	assert_eq!(
		Path::ElementGeneratedFile("Cocoon", "MainContext"),
		"Configuration/Generated/MainContext.rs"
	);

	assert_eq!(
		Path::ElementGeneratedFile("Vine", "RPC"),
		"Configuration/Generated/RPC.rs"
	);

	assert_eq!(Path::Module(Surface), "VSCodeAPI_workspace_openTextDocument");

	assert_eq!(
		Path::TileID("Mountain", Surface),
		"Mountain/VSCodeAPI/workspace/openTextDocument"
	);
}

#[test]
fn Path_Round_Trips_Every_Builder() {
	for Surface in [
		"VSCodeAPI/workspace/openTextDocument",
		"ExtHostRPC/MainThreadCommandsShape",
		"ExtHostRPC/MainThreadCommandsShape/$executeCommand",
		"MainThreadRPC/MainThreadCommandsShape/$executeCommand",
		"Node/fs",
		"VSCode/vs/workbench/Foo/bar",
	] {
		let Source = Path::SourceFile(Surface);

		assert_eq!(Path::FromSource(&Source), Some(Surface));

		assert_eq!(Path::FromFile(&Source), Some(Surface));

		let Generated = Path::GeneratedFile(Surface);

		assert_eq!(Path::FromGenerated(&Generated), Some(Surface));

		assert_eq!(Path::FromFile(&Generated), Some(Surface));

		let Override = Path::OverrideFile(Surface);

		assert_eq!(Path::FromOverride(&Override), Some(Surface));

		assert_eq!(Path::FromFile(&Override), Some(Surface));

		for Element in ["Mountain", "Cocoon", "Vine"] {
			let Element_Generated =
				Path::ElementGeneratedFile(Element, Surface);

			assert_eq!(
				Path::FromElementGenerated(Element, &Element_Generated),
				Some(Surface)
			);

			let Tile = Path::TileID(Element, Surface);

			assert_eq!(Path::FromTile(Element, &Tile), Some(Surface));
		}
	}

	let Rest = Path::RestFile("AgentDirectories");

	assert_eq!(Path::FromRest(&Rest), Some("AgentDirectories"));
}

#[test]
fn Path_Refuses_Outside_And_Index_Files() {
	assert_eq!(
		Path::FromGenerated("Configuration/Generated/Water/Module.rs"),
		None
	);

	assert_eq!(
		Path::FromGenerated("Configuration/Generated/Water/Matrix.rs"),
		None
	);

	assert_eq!(
		Path::FromGenerated(
			"Configuration/Generated/Water/ILanguageFeaturesService.rs"
		),
		None
	);

	assert_eq!(
		Path::FromOverride("Configuration/Override/Water/Module.rs"),
		None
	);

	assert_eq!(
		Path::FromElementGenerated(
			"Cocoon",
			"Configuration/Generated/Module.rs"
		),
		None
	);

	assert_eq!(
		Path::FromSource("Configuration/Source/Module.rs"),
		Some("Module")
	);

	assert_eq!(Path::FromSource("Configuration/Source/Foo.txt"), None);

	assert_eq!(Path::FromSource("Other/Foo.rs"), None);

	assert_eq!(Path::FromGenerated("Configuration/Generated/Water/.rs"), None);

	assert_eq!(Path::FromRest("Configuration/Generated/Rest/Foo.txt"), None);

	assert_eq!(Path::FromTile("Mountain", "Vine/Foo"), None);

	assert_eq!(Path::FromTile("Mountain", "Mountain/"), None);
}
