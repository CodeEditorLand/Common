//! # Common::Test::Boundary::Facades_Allow_Barrels_And_Refuse_Cross_Plane_Reexports: facades allow barrels and refuse cross-plane reexports

#[test]
fn Fn() {
	assert_eq!(
		Common::Boundary::Rule::FacadeRoot::Fn("pub use State::*;"),
		None
	);

	assert_eq!(
		Common::Boundary::Rule::FacadeRoot::Fn("pub use crate::X;"),
		None
	);

	assert_eq!(
		Common::Boundary::Rule::FacadeRoot::Fn("pub use self::X;"),
		None
	);

	assert_eq!(
		Common::Boundary::Rule::FacadeRoot::Fn("pub use super::X;"),
		None
	);

	assert_eq!(
		Common::Boundary::Rule::FacadeRoot::Fn("pub use Runtime::*;"),
		None
	);

	assert_eq!(
		Common::Boundary::Rule::FacadeRoot::Fn(
			"pub use ::Store::Cache::FactScan::Clear;"
		),
		Some("Store".to_string())
	);

	assert_eq!(
		Common::Boundary::Rule::FacadeRoot::Fn(
			"pub use Hosted::Execution::Capacity::{Background};"
		),
		Some("Hosted".to_string())
	);

	assert!(Common::Boundary::Rule::FacadeAllowed::Fn(
		"Configuration/Source/Fact/Scan/Cache/Store.rs",
		"Store"
	));

	assert!(Common::Boundary::Rule::FacadeAllowed::Fn(
		"Configuration/Source/RunTime/Execute/ReactorLanes/Capacity.rs",
		"Hosted"
	));

	assert!(!Common::Boundary::Rule::FacadeAllowed::Fn(
		"Configuration/Source/Fact/Scan/Cache/Store.rs",
		"Hosted"
	));

	assert!(!Common::Boundary::Rule::FacadeAllowed::Fn(
		"Configuration/Source/Other.rs",
		"Hosted"
	));
}
