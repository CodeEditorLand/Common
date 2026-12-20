//! # Workspace::FindFiles: find files matching a pattern
//!
//! ## Contract
//!
//! - `Fn(IncludePatternDTO, ExcludePatternDTO, MaxResults, UseIgnoreFiles,
//!   FollowSymlinks) -> Action::Struct<Arc<dyn Provider::Trait>, Common::Enum,
//!   Vec<Url>>`: builds an effect that calls
//!   `Provider::Trait::FindFilesInWorkSpace` and resolves to the matching file
//!   URIs.
//! - `MUST` clone `IncludePatternDTO` and `ExcludePatternDTO` on every
//!   execution so the effect can be applied more than once (mechanism:
//!   `.clone()` inside the closure).
//!
//! ## Limits
//!
//! - Does not match or walk the filesystem: `Workspace::Provider` answers and
//!   returns its own error through `Common::Enum`.
//! - Does not execute the effect: the returned `Action::Struct` runs when the
//!   caller applies it with a provider.

use std::sync::Arc;

use serde_json::Value;

use url::Url;

use super::Provider;

use crate::{Effect::Action, Error::Common};

/// Builds an effect that searches the workspace for files matching include and
/// exclude globs through `Provider::Trait`.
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
