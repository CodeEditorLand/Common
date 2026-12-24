//! # Surface::Path::Extract::FromOverride: Surface id from Mountain's override file path; refuses the tree's index

/// Surface id from Mountain's override file path; refuses the tree's index
/// files.
pub fn Fn(File:&str) -> Option<&str> {
	super::FromTree::Fn(super::super::Roots::WaterOverrideRoot::Const, File, true)
}

use crate::Surface::Path::Roots::SourceRoot::Const as SourceRoot;
use crate::Surface::Path::Roots::WaterGeneratedRoot::Const as WaterGeneratedRoot;
use crate::Surface::Path::Roots::WaterOverrideRoot::Const as WaterOverrideRoot;
use crate::Surface::Path::Roots::RestGeneratedRoot::Const as RestGeneratedRoot;
