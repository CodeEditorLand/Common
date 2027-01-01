//! # Common::Test::Surface::Identity_Checks_And_Validates: surface test

#[test]
fn Fn() {

	assert_eq!(
		Classify::Check::Fn("VSCodeAPI/workspace/openTextDocument"),

		Ok(Kind::IdentityKindEnum::VSCodeAPI)
	);

	assert_eq!(
		Classify::Check::Fn("ExtHostRPC/MainThreadCommandsShape"),

		Ok(Kind::IdentityKindEnum::ExtHostRPC)
	);

	assert_eq!(
		Classify::Check::Fn(
			"ExtHostRPC/MainThreadCommandsShape/$executeCommand"
		),

		Ok(Kind::IdentityKindEnum::ExtHostRPC)
	);

	assert_eq!(
		Classify::Check::Fn("MainThreadRPC/MainThreadCommandsShape"),

		Ok(Kind::IdentityKindEnum::MainThreadRPC)
	);

	assert_eq!(
		Classify::Check::Fn(
			"MainThreadRPC/MainThreadCommandsShape/$executeCommand"
		),

		Ok(Kind::IdentityKindEnum::MainThreadRPC)
	);

	assert_eq!(
		Classify::Check::Fn("Node/worker_threads"),

		Ok(Kind::IdentityKindEnum::Node)
	);

	assert_eq!(
		Classify::Check::Fn(
			"VSCode/vs/workbench/services/extHost/ExtHost/activate"
		),

		Ok(Kind::IdentityKindEnum::VSCode)
	);

	assert_eq!(
		Classify::Check::Fn("Other/fetchTasks"),

		Ok(Kind::IdentityKindEnum::Other)
	);

	assert!(Classify::Check::Fn("").is_err());

	assert!(Classify::Check::Fn("VSCodeAPI/workspace").is_err());

	assert!(
		Classify::Check::Fn("VSCodeAPI/workspace/openTextDocument/extra")
			.is_err()
	);

	assert!(
		Classify::Check::Fn("ExtHostRPC/MainThreadCommandsShape/$").is_err()
	);

	assert!(Classify::Check::Fn("MainThreadRPC/Shape/$method/extra").is_err());

	assert!(Classify::Check::Fn("Node/").is_err());

	assert!(Classify::Check::Fn("Node/fs/promises").is_err());

	assert!(Classify::Check::Fn("VSCode/only/two").is_err());

	assert!(Classify::Check::Fn("VSCode/vs/workbench/Foo/").is_err());

	assert!(Classify::Check::Fn("Other/has space").is_err());

	assert!(Classify::Valid::Fn("Other/fetchTasks"));

	assert!(!Classify::Valid::Fn(""));
}

use Common::Surface::{
	Identity::{Build, Classify, Kind},
	Path::{Build as PathBuild, Extract, Roots},
};
