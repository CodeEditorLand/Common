//! # Common::Test::Surface::Path_Refuses_Outside_And_Malformed_Files: surface test

#[test]
fn Fn() {
	assert_eq!(
		Extract::FromSource::Fn("Configuration/Source/Module.rs"),
		Some("Module")
	);

	assert_eq!(
		Extract::FromSource::Fn("Configuration/Source/.rs"),
		None
	);

	assert_eq!(
		Extract::FromSource::Fn("Configuration/Source/Foo.txt"),
		None
	);

	assert_eq!(Extract::FromSource::Fn("Other/Foo.rs"), None);

	assert_eq!(
		Extract::FromRest::Fn("Configuration/Generated/Rest/Foo.txt"),
		None
	);

	assert_eq!(
		Extract::FromRest::Fn("Configuration/Generated/Rest/.rs"),
		None
	);

	assert_eq!(Extract::FromRest::Fn("Other/Foo.rs"), None);

	assert_eq!(Extract::FromTile::Fn("Mountain", "Vine/Foo"), None);

	assert_eq!(Extract::FromTile::Fn("Mountain", "Mountain/"), None);
}

use Common::Surface::Path::Extract;
