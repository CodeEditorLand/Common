//! # Probe::ToolInstall::Query::Dir: Resolves a directory row (`Absolute`, `HomeRelative`, `EnvDir`) to a

/// Resolves a directory row (`Absolute`, `HomeRelative`, `EnvDir`) to a
/// `PathBuf`; returns `None` for base-relative rows or a missing `$HOME`.
pub fn Fn(Row:&super::super::Shape::Root::Struct) -> Option<PathBuf> {

	Some(match Row.Kind {
		super::super::Shape::Kind::Enum::Absolute => PathBuf::from(Row.Path),

		super::super::Shape::Kind::Enum::HomeRelative => {
			PathBuf::from(super::Home::Fn()?).join(Row.Path)
		},

		super::super::Shape::Kind::Enum::EnvDir { Env, HomeFallback } => {
			let RootDir = match Hosted::Environment::Read::String(Env) {
				Some(Value) => PathBuf::from(Value),

				None => PathBuf::from(super::Home::Fn()?).join(HomeFallback?),
			};

			if Row.Path.is_empty() { RootDir } else { RootDir.join(Row.Path) }
		},

		super::super::Shape::Kind::Enum::ResourceRelative
		| super::super::Shape::Kind::Enum::ExecutableRelative => {
			return None;
		},
	})
}

use std::path::PathBuf;
