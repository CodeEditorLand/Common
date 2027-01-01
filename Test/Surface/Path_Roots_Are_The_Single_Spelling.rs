//! # Common::Test::Surface::Path_Roots_Are_The_Single_Spelling: path root hierarchy contract
//!
//! ## Contract
//!
//! - Every path root is a non-empty canonical prefix rooted under the single
//!   Configuration root; source and generated roots extend the same root and
//!   never spell independent trees.
//! - Surface generated/override roots extend the generated/override trees; Rest
//!   generated root extends the generated tree (L5 one owner per path spelling,
//!   L12 no parallel roots).

#[test]
fn Fn() {

	for Root in [
		Roots::Root::Const,

		Roots::SourceRoot::Const,

		Roots::GeneratedRoot::Const,

		Roots::SurfaceGeneratedRoot::Const,

		Roots::SurfaceOverrideRoot::Const,

		Roots::RestGeneratedRoot::Const,
	] {
		assert!(!Root.is_empty(), "path root must be non-empty");
	}

	assert!(Roots::SourceRoot::Const.starts_with(Roots::Root::Const));

	assert!(Roots::GeneratedRoot::Const.starts_with(Roots::Root::Const));

	assert!(
		Roots::SurfaceGeneratedRoot::Const
			.starts_with(Roots::GeneratedRoot::Const)
	);

	assert!(
		Roots::RestGeneratedRoot::Const
			.starts_with(Roots::GeneratedRoot::Const)
	);

	assert!(Roots::SurfaceOverrideRoot::Const.contains("Override"));

	assert!(!Roots::SurfaceGeneratedRoot::Const.ends_with(Roots::Root::Const));
}

use Common::Surface::{
	Identity::{Build, Classify, Kind},
	Path::{Build as PathBuild, Extract, Roots},
};
