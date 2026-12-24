//! # Surface::Path::Roots::ElementGeneratedRoot: The generated root for `Element`: Mountain uses `WaterGeneratedRoot`,

use crate::Surface::Path::Roots::SourceRoot::Const as SourceRoot;
use crate::Surface::Path::Roots::WaterGeneratedRoot::Const as WaterGeneratedRoot;
use crate::Surface::Path::Roots::WaterOverrideRoot::Const as WaterOverrideRoot;
use crate::Surface::Path::Roots::RestGeneratedRoot::Const as RestGeneratedRoot;

/// The generated root for `Element`: Mountain uses `Roots::WaterGeneratedRoot::Const`,
/// Cocoon/Vine use `Roots::GeneratedRoot::Const`.
pub fn Fn(Element:&str) -> &'static str {
	match Element {
		"Mountain" => super::WaterGeneratedRoot::Const,

		_ => super::GeneratedRoot::Const,
	}
}
