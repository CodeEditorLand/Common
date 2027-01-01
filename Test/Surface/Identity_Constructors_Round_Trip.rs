//! # Common::Test::Surface::Identity_Constructors_Round_Trip: surface test

#[test]
fn Fn() {

	let API = Build::VSCodeAPI::Fn("workspace", "openTextDocument");

	assert_eq!(API, "VSCodeAPI/workspace/openTextDocument");

	assert_eq!(
		Classify::Check::Fn(&API),

		Ok(Kind::IdentityKindEnum::VSCodeAPI)
	);

	let Shape = Build::ExtHostRPC::Fn("MainThreadCommandsShape", None);

	assert_eq!(Shape, "ExtHostRPC/MainThreadCommandsShape");

	assert_eq!(
		Classify::Check::Fn(&Shape),

		Ok(Kind::IdentityKindEnum::ExtHostRPC)
	);

	let Method = Build::ExtHostRPC::Fn(
		"MainThreadCommandsShape",

		Some("executeCommand"),
	);

	assert_eq!(Method, "ExtHostRPC/MainThreadCommandsShape/$executeCommand");

	assert_eq!(
		Classify::Check::Fn(&Method),

		Ok(Kind::IdentityKindEnum::ExtHostRPC)
	);

	let Main = Build::MainThreadRPC::Fn("MainThreadCommandsShape", None);

	assert_eq!(Main, "MainThreadRPC/MainThreadCommandsShape");

	assert_eq!(
		Classify::Check::Fn(&Main),

		Ok(Kind::IdentityKindEnum::MainThreadRPC)
	);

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

		Ok(Kind::IdentityKindEnum::MainThreadRPC)
	);

	let Node = Build::Node::Fn("fs");

	assert_eq!(Node, "Node/fs");

	assert_eq!(Classify::Check::Fn(&Node), Ok(Kind::IdentityKindEnum::Node));

	let Module = Build::VSCode::Fn(
		"vs/workbench/services/extHostExtensionService",

		"ExtHostExtensionService",

		"activate",
	);

	assert_eq!(
		Module,

		"VSCode/vs/workbench/services/extHostExtensionService/ExtHostExtensionService/activate"
	);

	assert_eq!(
		Classify::Check::Fn(&Module),

		Ok(Kind::IdentityKindEnum::VSCode)
	);
}

use Common::Surface::{
	Identity::{Build, Classify, Kind},
	Path::{Build as PathBuild, Extract, Roots},
};
