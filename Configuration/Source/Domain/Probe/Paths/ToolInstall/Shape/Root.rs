//! # Probe::ToolInstall::Shape::Root: Root

#[derive(Debug)]
/// One tool install root row.
pub struct Struct {

	/// Tool key the row belongs to.
	pub Tool:&'static str,

	/// How `Path` is anchored.
	pub Kind:super::Kind::Enum,

	/// Absolute path, home-relative path, env-root suffix or base-relative
	/// path, depending on `Shape::Kind::Enum`.
	pub Path:&'static str,
}

use std::path::PathBuf;
