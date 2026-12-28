//! # Common::Test::Surface::Path_Refuses_Outside_And_Index_Files: surface test

#[test]
fn Fn() {

	assert_eq!(
		Extract::FromGenerated::Fn("Configuration/Generated/Water/Module.rs"),

		None
	);

	assert_eq!(
		Extract::FromGenerated::Fn("Configuration/Generated/Water/Matrix.rs"),

		None
	);

	assert_eq!(
		Extract::FromGenerated::Fn(
			"Configuration/Generated/Water/ILanguageFeaturesService.rs"
		),

		None
	);

	assert_eq!(
		Extract::FromOverride::Fn("Configuration/Override/Water/Module.rs"),

		None
	);

	assert_eq!(
		Extract::FromElementGenerated::Fn(
			"Cocoon",

			"Configuration/Generated/Module.rs"
		),

		None
	);

	assert_eq!(
		Extract::FromSource::Fn("Configuration/Source/Module.rs"),

		Some("Module")
	);

	assert_eq!(Extract::FromSource::Fn("Configuration/Source/Foo.txt"), None);

	assert_eq!(Extract::FromSource::Fn("Other/Foo.rs"), None);

	assert_eq!(
		Extract::FromGenerated::Fn("Configuration/Generated/Water/.rs"),

		None
	);

	assert_eq!(
		Extract::FromRest::Fn("Configuration/Generated/Rest/Foo.txt"),

		None
	);

	assert_eq!(Extract::FromTile::Fn("Mountain", "Vine/Foo"), None);

	assert_eq!(Extract::FromTile::Fn("Mountain", "Mountain/"), None);
}

use Common::Surface::{
	Identity::{Build, Classify, Kind},
	Path::{Build as PathBuild, Extract, Roots},
};
