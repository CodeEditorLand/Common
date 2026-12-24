//! # Common::Test::Surface::Identity_Classifies_Known_Families: surface test

use Common::Surface::Identity::{Build, Classify, Kind};
use Common::Surface::Path::{Build as PathBuild, Extract, Roots};

#[test]
fn Fn() {
	assert_eq!(
		Classify::Classify::Fn("VSCodeAPI/workspace/openTextDocument"),
		Kind::Enum::VSCodeAPI
	);

	assert_eq!(
		Classify::Classify::Fn("ExtHostRPC/MainThreadCommandsShape"),
		Kind::Enum::ExtHostRPC
	);

	assert_eq!(
		Classify::Classify::Fn(
			"MainThreadRPC/MainThreadCommandsShape/$executeCommand"
		),
		Kind::Enum::MainThreadRPC
	);

	assert_eq!(Classify::Classify::Fn("Node/fs"), Kind::Enum::Node);

	assert_eq!(
		Classify::Classify::Fn("VSCode/vs/workbench/Foo/bar"),
		Kind::Enum::VSCode
	);

	assert_eq!(Classify::Classify::Fn("Other/fetchTasks"), Kind::Enum::Other);
}
