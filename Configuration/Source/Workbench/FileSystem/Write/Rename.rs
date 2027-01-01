//! # FileSystem::Rename: rename or move an entry
//!
//! ## Contract
//!
//! - `Fn(Source: PathBuf, Target: PathBuf, Overwrite: bool) ->
//!   Action::EffectActionRow<Arc<dyn Writer::ContractWriter>, Common::Enum,
//!   ()>`: builds an effect that calls `Writer::ContractWriter::Rename(Source,
//!   Target, Overwrite)`.
//! - `MUST NOT` swallow a failure: the effect returns the provider's
//!   `Result<(), Common::Enum>` unchanged (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not perform the rename or decide what `Overwrite` means;
//!   `Writer::ContractWriter` owns the operation and its error.

/// Builds an effect that renames or moves an entry from `Source` to `Target`
/// through `Writer::ContractWriter`.
///
/// # Errors
///
/// The returned effect resolves to `Common::Enum` when
/// `Writer::ContractWriter::Rename` fails.
pub fn Fn(
	Source: PathBuf,

	Target: PathBuf,

	Overwrite: bool,
) -> Action::EffectActionRow<
	Arc<dyn Writer::ContractWriter>,
	Common::ErrorCommon,
	(),
> {
	Action::EffectActionRow::New(Arc::new(
		move |Writer: Arc<dyn Writer::ContractWriter>| {
			let SourceClone = Source.clone();

			let TargetClone = Target.clone();

			Box::pin(async move {
				Writer.Rename(&SourceClone, &TargetClone, Overwrite).await
			})
		},
	))
}

use std::{path::PathBuf, sync::Arc};

use crate::{Effect::Action, Error::Common, FileSystem::Writer};
