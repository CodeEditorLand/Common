//! # Surface::Path::Build::SourceFile: Manual source file for `Surface`: `Configuration/Source/<Surface>.rs`

use crate::Surface::Path::Roots::SourceRoot::Const as SourceRoot;
use crate::Surface::Path::Roots::WaterGeneratedRoot::Const as WaterGeneratedRoot;
use crate::Surface::Path::Roots::WaterOverrideRoot::Const as WaterOverrideRoot;
use crate::Surface::Path::Roots::RestGeneratedRoot::Const as RestGeneratedRoot;

/// Manual source file for `Surface`: `Configuration/Source/<Surface>.rs`.
pub fn Fn(Surface:&str) -> String {
	format!("{SourceRoot}/{Surface}.rs")
}
