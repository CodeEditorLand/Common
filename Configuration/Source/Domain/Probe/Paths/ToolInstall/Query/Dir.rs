//! # Probe::ToolInstall::Query::Dir: Resolves a directory row (`Absolute`, `HomeRelative`, `EnvDir`) to a

use std::path::PathBuf;

/// Resolves a directory row (`Absolute`, `HomeRelative`, `EnvDir`) to a
/// `PathBuf`; returns `None` for base-relative rows or a missing `$HOME`.
pub fn Fn(Row:&super::super::Shape::Root::Struct) -> Option<PathBuf> {
	Some(match Row.super::super::Shape::Kind::Enum {
		super::super::Shape::Kind::Enum::Absolute => PathBuf::from(Row.Path),

		super::super::Shape::Kind::Enum::HomeRelative => PathBuf::from(super::Home::Fn()?).join(Row.Path),

		super::super::Shape::Kind::Enum::EnvDir { Env, HomeFallback } => {
			let RootDir = match std::env::var(Env) {
				Ok(Value) => PathBuf::from(Value),

				Err(_) => PathBuf::from(super::Home::Fn()?).join(HomeFallback?),
			};

			if Row.Path.is_empty() { RootDir } else { RootDir.join(Row.Path) }
		},

		super::super::Shape::Kind::Enum::ResourceRelative | super::super::Shape::Kind::Enum::ExecutableRelative => {
			return None;
		},
	})
}
