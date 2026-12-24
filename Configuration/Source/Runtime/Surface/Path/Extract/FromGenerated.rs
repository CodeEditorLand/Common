//! # Surface::Path::Extract::FromGenerated: Surface id from Mountain's generated file path; refuses the tree's index

use crate::Surface::Path::Roots::SourceRoot::Const as SourceRoot;
use crate::Surface::Path::Roots::WaterGeneratedRoot::Const as WaterGeneratedRoot;
use crate::Surface::Path::Roots::WaterOverrideRoot::Const as WaterOverrideRoot;
use crate::Surface::Path::Roots::RestGeneratedRoot::Const as RestGeneratedRoot;

/// Surface id from Mountain's generated file path; refuses the tree's index
/// files.
pub fn Fn(File:&str) -> Option<&str> {
	super::FromTree::Fn(super::super::Roots::WaterGeneratedRoot::Const, File, true)
}
