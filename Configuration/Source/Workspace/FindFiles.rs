//! # Workspace::FindFiles: find files matching a pattern
//!
//! ## What this is
//!
//! Declarative `Action::Struct` that searches the workspace for files matching
//! include/exclude globs through the `Workspace::Provider::Trait` capability,
//! with result limit, ignore-file and symlink flags, resolving to `Vec<Url>`.
//!
//! ## What it refuses
//!
//! - Nothing locally: `FindFilesInWorkSpace` returns the provider's own error
//!   through `Common::Enum`.

use std::sync::Arc;

use serde_json::Value;
use url::Url;

use super::Provider;
use crate::{Effect::Action, Error::Common};

/// Creates an effect that, when executed, will find files within the workspace
/// based on include and exclude glob patterns.
/// It uses the `Workspace::Provider::Trait` capability from the environment to
/// perform the search.
///
/// # Parameters
/// * `IncludePatternDTO`: A `serde_json::Value` representing the glob pattern
///   to include.
/// * `ExcludePatternDTO`: An optional `serde_json::Value` for files/folders to
///   exclude.
/// * `MaxResults`: An optional limit on the number of results to return.
/// * `UseIgnoreFiles`: Whether to respect `.gitignore`-style ignore files.
/// * `FollowSymlinks`: Whether to follow symbolic links during the search.
///
/// # Returns
/// An `Action::Struct` that resolves with a `Vec<Url>` of the matching file
/// URIs.
pub fn Fn(
	IncludePatternDTO:Value,

	ExcludePatternDTO:Option<Value>,

	MaxResults:Option<usize>,

	UseIgnoreFiles:bool,

	FollowSymlinks:bool,
) -> Action::Struct<Arc<dyn Provider::Trait>, Common::Enum, Vec<Url>> {
	Action::Struct::New(Arc::new(move |Capability:Arc<dyn Provider::Trait>| {
		let IncludeClone = IncludePatternDTO.clone();

		let ExcludeClone = ExcludePatternDTO.clone();

		Box::pin(async move {
			Capability
				.FindFilesInWorkSpace(
					IncludeClone,
					ExcludeClone,
					MaxResults,
					UseIgnoreFiles,
					FollowSymlinks,
				)
				.await
		})
	}))
}
