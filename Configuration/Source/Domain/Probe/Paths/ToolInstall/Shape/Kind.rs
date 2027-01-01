//! # Probe::ToolInstall::Shape::Kind: Kind

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// How a row's `Path` is anchored.
pub enum ShapeKindEnum {
	/// `Path` is an absolute directory.
	Absolute,

	/// `Path` is joined to `$HOME`.
	HomeRelative,

	/// Shape::Root::ShapeRootRow comes from `Env` when set, else `$HOME` +
	/// `HomeFallback`; `Path` is a suffix joined to that root (empty for the
	/// root itself).
	EnvDir {
		/// Environment variable naming the root.
		Env: &'static str,

		/// Home-relative fallback when `Env` is unset, or `None` for no
		/// fallback.
		HomeFallback: Option<&'static str>,
	},

	/// `Path` is relative to Tauri's resource directory.
	ResourceRelative,

	/// `Path` is relative to the executable's directory.
	ExecutableRelative,
}

use std::path::PathBuf;
