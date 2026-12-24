//! # Environment::Keys::PlistSkip: The build-time keys that must not leak into the bundle's `LSEnvironment`

/// The build-time keys that must not leak into the bundle's `LSEnvironment`.
pub const Const:&[&str] =
	&["CargoFeatures", "CocoonTierDefine", "NODE_ENV"];
