//! # Surface::Path::Roots::GeneratedRoot: Shared generated tree root (`Configuration/Generated`)

/// Shared generated tree root (`Configuration/Generated`), the parent of the
/// Surface and Rest generated trees.
pub const Const: &str = "Configuration/Generated";

use crate::Surface::Path::Roots::{
	RestGeneratedRoot::Const as RestGeneratedRoot,
	SourceRoot::Const as SourceRoot,
	SurfaceGeneratedRoot::Const as SurfaceGeneratedRoot,
	SurfaceOverrideRoot::Const as SurfaceOverrideRoot,
};
