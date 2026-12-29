//! # Surface::Path::Roots::ElementGeneratedRoot: The generated root for `Element`: Mountain uses `SurfaceGeneratedRoot`,

/// The generated root for `Element`: Mountain uses
/// `Roots::SurfaceGeneratedRoot::Const`, Cocoon/Vine use
/// `Roots::GeneratedRoot::Const`.
pub fn Fn(Element:&str) -> &'static str {
	match Element {
		"Mountain" => super::SurfaceGeneratedRoot::Const,

		_ => super::GeneratedRoot::Const,
	}
}

use crate::Surface::Path::Roots::{
	RestGeneratedRoot::Const as RestGeneratedRoot,
	SourceRoot::Const as SourceRoot,
	SurfaceGeneratedRoot::Const as SurfaceGeneratedRoot,
	SurfaceOverrideRoot::Const as SurfaceOverrideRoot,
};
