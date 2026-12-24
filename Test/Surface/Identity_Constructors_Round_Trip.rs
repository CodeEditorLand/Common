//! # Common::Test::Surface::Identity_Constructors_Round_Trip: surface test

#[test]
fn Fn() {
	let API = Build::VSCodeAPI::Fn("workspace", "openTextDocument");

	assert_eq!(API, "VSCodeAPI/workspace/openTextDocument");

	assert_eq!(Classify::Check::Fn(&API), Ok(Kind::Enum::VSCodeAPI));

	let Shape = Build::ExtHostRPC::Fn("MainThreadCommandsShape", None);

	assert_eq!(Shape, "ExtHostRPC/MainThreadCommandsShape");

	assert_eq!(Classify::Check::Fn(&Shape), Ok(Kind::Enum::ExtHostRPC));

	let Method =
		Build::ExtHostRPC::Fn("MainThreadCommandsShape", Some("executeCommand"));

	assert_eq!(Method, "ExtHostRPC/MainThreadCommandsShape/$executeCommand");

	assert_eq!(Classify::Check::Fn(&Method), Ok(Kind::Enum::ExtHostRPC));

	let Main = Build::MainThreadRPC::Fn("MainThreadCommandsShape", None);

	assert_eq!(Main, "MainThreadRPC/MainThreadCommandsShape");

	assert_eq!(Classify::Check::Fn(&Main), Ok(Kind::Enum::MainThreadRPC));

	let Main_Method = Build::MainThreadRPC::Fn(
		"MainThreadCommandsShape",
		Some("executeCommand"),
	);

	assert_eq!(
		Main_Method,
		"MainThreadRPC/MainThreadCommandsShape/$executeCommand"
	);

	assert_eq!(
		Classify::Check::Fn(&Main_Method),
		Ok(Kind::Enum::MainThreadRPC)
	);

	let Node = Build::Node::Fn("fs");

	assert_eq!(Node, "Node/fs");

	assert_eq!(Classify::Check::Fn(&Node), Ok(Kind::Enum::Node));

	let Module = Build::VSCode::Fn(
		"vs/workbench/services/extHostExtensionService",
		"ExtHostExtensionService",
		"activate",
	);

	assert_eq!(
		Module,
		"VSCode/vs/workbench/services/extHostExtensionService/ExtHostExtensionService/activate"
	);

	assert_eq!(Classify::Check::Fn(&Module), Ok(Kind::Enum::VSCode));
}

use Common::Surface::Identity::{Build, Classify, Kind};
use Common::Surface::Path::{Build as PathBuild, Extract, Roots};
