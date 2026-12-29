//! # Surface::Path::Roots: tree roots

/// Root of the Configuration trees, relative to the Element root.
pub mod Root;

/// Hand-authored source tree.
pub mod SourceRoot;

/// Shared generated tree root (`Configuration/Generated`).
pub mod GeneratedRoot;

/// Mountain's Maintain-generated surface tree root.
pub mod SurfaceGeneratedRoot;

/// Mountain's authored override tree root.
pub mod SurfaceOverrideRoot;

/// Build-generated Rest table tree.
pub mod RestGeneratedRoot;
