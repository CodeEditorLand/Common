//! # Surface::Path::Extract::FromFile: Surface id from a file in the Source, Generated or Override tree

/// Surface id from a file in the Source, Generated or Override tree.
pub fn Fn(File:&str) -> Option<&str> {
	super::FromSource::Fn(File)
		.or_else(|| super::FromGenerated::Fn(File))
		.or_else(|| super::FromOverride::Fn(File))
}

use crate::Surface::Path::Roots::{
	RestGeneratedRoot::Const as RestGeneratedRoot,
	SourceRoot::Const as SourceRoot,
	SurfaceGeneratedRoot::Const as SurfaceGeneratedRoot,
	SurfaceOverrideRoot::Const as SurfaceOverrideRoot,
};
