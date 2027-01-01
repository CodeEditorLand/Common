//! # FileSystem::Delete: delete a file or directory
//!
//! ## Contract
//!
//! - `Fn(Path: PathBuf, Recursive: bool, UseTrash: bool) ->
//!   Action::EffectActionRow<Arc<dyn Writer::ContractWriter>, Common::Enum,
//!   ()>`: builds an effect that calls `Writer::ContractWriter::Delete(Path,
//!   Recursive, UseTrash)`.
//! - `MUST NOT` swallow a failure: the effect returns the provider's
//!   `Result<(), Common::Enum>` unchanged (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not delete anything or decide how `Recursive` and `UseTrash` are
//!   honoured; `Writer::ContractWriter` owns the operation and its error.

/// Builds an effect that deletes a file or directory at `Path` through
/// `Writer::ContractWriter`.
///
/// # Errors
///
/// The returned effect resolves to `Common::Enum` when
/// `Writer::ContractWriter::Delete` fails.
pub fn Fn(
	Path: PathBuf,

	Recursive: bool,

	UseTrash: bool,
) -> Action::EffectActionRow<
	Arc<dyn Writer::ContractWriter>,
	Common::ErrorCommon,
	(),
> {
	Action::EffectActionRow::New(Arc::new(
		move |Writer: Arc<dyn Writer::ContractWriter>| {
			let PathClone = Path.clone();

			Box::pin(async move {
				Writer.Delete(&PathClone, Recursive, UseTrash).await
			})
		},
	))
}

use std::{path::PathBuf, sync::Arc};

use crate::{Effect::Action, Error::Common, FileSystem::Writer};
