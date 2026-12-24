//! # Surface::Path::Build::ElementGeneratedFile: Generated file for `Element` under its Water root:

use crate::Surface::Path::Roots::SourceRoot::Const as SourceRoot;
use crate::Surface::Path::Roots::WaterGeneratedRoot::Const as WaterGeneratedRoot;
use crate::Surface::Path::Roots::WaterOverrideRoot::Const as WaterOverrideRoot;
use crate::Surface::Path::Roots::RestGeneratedRoot::Const as RestGeneratedRoot;

/// Generated file for `Element` under its Water root:
/// `Configuration/Generated/Water/<Surface>.rs` for Mountain and
/// `Configuration/Generated/<Surface>.rs` for Cocoon/Vine.
pub fn Fn(Element:&str, Surface:&str) -> String {
	format!("{}/{}.rs", super::super::Roots::ElementGeneratedRoot::Fn(Element), Surface)
}
