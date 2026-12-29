//! # Surface::Path::Roots: tree roots and the generated-root selector

/// Root of the Configuration trees, relative to the Element root.
pub mod Root;

/// Hand-authored source tree.
pub mod SourceRoot;

/// Cocoon/Vine Water-generated tree root.
pub mod GeneratedRoot;

/// Mountain's Water-generated tile tree.
pub mod SurfaceGeneratedRoot;

/// Mountain's authored override tree.
pub mod SurfaceOverrideRoot;

/// Build-generated Rest table tree.
pub mod RestGeneratedRoot;

/// The generated root for `Element`: Mountain uses
/// `Roots::SurfaceGeneratedRoot::Const`, Cocoon/Vine use
/// `Roots::GeneratedRoot::Const`.
pub mod ElementGeneratedRoot;
