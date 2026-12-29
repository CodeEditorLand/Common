//! # Surface::Path::Build::ElementGeneratedFile: Generated file for `Element` under its Water root:

/// Generated file for `Element` under its Water root:
/// `Configuration/Generated/Surface/<Surface>.rs` for Mountain and
/// `Configuration/Generated/<Surface>.rs` for Cocoon/Vine.
pub fn Fn(Element:&str, Surface:&str) -> String {
	format!(
		"{}/{}.rs",
		super::super::Roots::ElementGeneratedRoot::Fn(Element),
		Surface
	)
}

use crate::Surface::Path::Roots::{
	RestGeneratedRoot::Const as RestGeneratedRoot,
	SourceRoot::Const as SourceRoot,
	SurfaceGeneratedRoot::Const as SurfaceGeneratedRoot,
	SurfaceOverrideRoot::Const as SurfaceOverrideRoot,
};
