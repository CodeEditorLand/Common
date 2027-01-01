//! # Workspace::FindFiles: find files matching a pattern
//!
//! ## Contract
//!
//! - `Fn(IncludePatternDTO, ExcludePatternDTO, MaxResults, UseIgnoreFiles,
//!   FollowSymlinks) -> Action::EffectActionRow<Arc<dyn
//!   Provider::WorkspaceProviderTrait>, Common::Enum, Vec<URL>>`: builds an
//!   effect that calls `Provider::WorkspaceProviderTrait::FindFilesInWorkSpace`
//!   and resolves to the matching file URIs.
//! - `MUST` clone `IncludePatternDTO` and `ExcludePatternDTO` on every
//!   execution so the effect can be applied more than once (mechanism:
//!   `.clone()` inside the closure).
//!
//! ## Limits
//!
//! - Does not match or walk the filesystem: `Workspace::Provider` answers and
//!   returns its own error through `Common::Enum`.
//! - Does not execute the effect: the returned `Action::EffectActionRow` runs
//!   when the caller applies it with a provider.

/// Builds an effect that searches the workspace for files matching include and
/// exclude globs through `Provider::WorkspaceProviderTrait`.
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
/// An `Action::EffectActionRow` that resolves with a `Vec<URL>` of the matching
/// file URIs.
pub fn Fn(
	IncludePatternDTO: Value,

	ExcludePatternDTO: Option<Value>,

	MaxResults: Option<usize>,

	UseIgnoreFiles: bool,

	FollowSymlinks: bool,
) -> Action::EffectActionRow<
	Arc<dyn Provider::WorkspaceProviderTrait>,
	Common::ErrorCommon,
	Vec<Url>,
> {
	Action::EffectActionRow::New(Arc::new(
		move |Capability: Arc<dyn Provider::WorkspaceProviderTrait>| {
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
		},
	))
}

use std::sync::Arc;

use serde_json::Value;
use url::Url;

use super::Provider;
use crate::{Effect::Action, Error::Common};
