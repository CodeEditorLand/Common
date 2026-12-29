//! # Surface::Path::Extract::FromSource: Surface id from a manual source file path

/// Surface id from a manual source file path.
pub fn Fn(File:&str) -> Option<&str> {
	super::FromTree::Fn(super::super::Roots::SourceRoot::Const, File, false)
}

use crate::Surface::Path::Roots::{
	RestGeneratedRoot::Const as RestGeneratedRoot,
	SourceRoot::Const as SourceRoot,
	SurfaceGeneratedRoot::Const as SurfaceGeneratedRoot,
	SurfaceOverrideRoot::Const as SurfaceOverrideRoot,
};
