//! # Surface::Path::Roots::ElementGeneratedRoot: The generated root for `Element`: Mountain uses `WaterGeneratedRoot`,

/// The generated root for `Element`: Mountain uses
/// `Roots::WaterGeneratedRoot::Const`, Cocoon/Vine use
/// `Roots::GeneratedRoot::Const`.
pub fn Fn(Element:&str) -> &'static str {

	match Element {
		"Mountain" => super::WaterGeneratedRoot::Const,

		_ => super::GeneratedRoot::Const,
	}
}

use crate::Surface::Path::Roots::{
	RestGeneratedRoot::Const as RestGeneratedRoot,
	SourceRoot::Const as SourceRoot,
	WaterGeneratedRoot::Const as WaterGeneratedRoot,
	WaterOverrideRoot::Const as WaterOverrideRoot,
};
