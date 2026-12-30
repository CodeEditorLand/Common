//! # Common::Test::Surface::Path_Roots_Are_The_Single_Spelling: surface test

#[test]
fn Fn() {

	assert_eq!(Roots::Root::Const, "Configuration");

	assert_eq!(Roots::SourceRoot::Const, "Configuration/Source");

	assert_eq!(Roots::GeneratedRoot::Const, "Configuration/Generated");

	assert_eq!(
		Roots::SurfaceGeneratedRoot::Const,

		"Configuration/Generated/Surface"
	);

	assert_eq!(
		Roots::SurfaceOverrideRoot::Const,

		"Configuration/Override/Surface"
	);

	assert_eq!(Roots::RestGeneratedRoot::Const, "Configuration/Generated/Rest");
}

use Common::Surface::{
	Identity::{Build, Classify, Kind},
	Path::{Build as PathBuild, Extract, Roots},
};
