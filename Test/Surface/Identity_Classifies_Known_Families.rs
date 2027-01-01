//! # Common::Test::Surface::Identity_Classifies_Known_Families: surface test

#[test]
fn Fn() {

	assert_eq!(
		Classify::Classify::Fn("VSCodeAPI/workspace/openTextDocument"),

		Kind::IdentityKindEnum::VSCodeAPI
	);

	assert_eq!(
		Classify::Classify::Fn("ExtHostRPC/MainThreadCommandsShape"),

		Kind::IdentityKindEnum::ExtHostRPC
	);

	assert_eq!(
		Classify::Classify::Fn(
			"MainThreadRPC/MainThreadCommandsShape/$executeCommand"
		),

		Kind::IdentityKindEnum::MainThreadRPC
	);

	assert_eq!(Classify::Classify::Fn("Node/fs"), Kind::IdentityKindEnum::Node);

	assert_eq!(
		Classify::Classify::Fn("VSCode/vs/workbench/Foo/bar"),

		Kind::IdentityKindEnum::VSCode
	);

	assert_eq!(
		Classify::Classify::Fn("Other/fetchTasks"),

		Kind::IdentityKindEnum::Other
	);
}

use Common::Surface::{
	Identity::{Build, Classify, Kind},
	Path::{Build as PathBuild, Extract, Roots},
};
