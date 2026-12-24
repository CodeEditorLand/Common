//! # Common::Test::Surface::Path_Roots_Are_The_Single_Spelling: surface test

#[test]
fn Fn() {
	assert_eq!(Roots::Root::Const, "Configuration");

	assert_eq!(Roots::SourceRoot::Const, "Configuration/Source");

	assert_eq!(Roots::GeneratedRoot::Const, "Configuration/Generated");

	assert_eq!(Roots::WaterGeneratedRoot::Const, "Configuration/Generated/Water");

	assert_eq!(Roots::WaterOverrideRoot::Const, "Configuration/Override/Water");

	assert_eq!(Roots::RestGeneratedRoot::Const, "Configuration/Generated/Rest");
}

use Common::Surface::Identity::{Build, Classify, Kind};
use Common::Surface::Path::{Build as PathBuild, Extract, Roots};
