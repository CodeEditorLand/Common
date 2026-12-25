//! # Surface::Path::Build::Module: Module identifier for `Surface` in a `Module.rs` index: the surface with

/// Module identifier for `Surface` in a `Module.rs` index: the surface with
/// `/` replaced by `_`.
pub fn Fn(Surface:&str) -> String { Surface.replace('/', "_") }

use crate::Surface::Path::Roots::{
	RestGeneratedRoot::Const as RestGeneratedRoot,
	SourceRoot::Const as SourceRoot,
	WaterGeneratedRoot::Const as WaterGeneratedRoot,
	WaterOverrideRoot::Const as WaterOverrideRoot,
};
