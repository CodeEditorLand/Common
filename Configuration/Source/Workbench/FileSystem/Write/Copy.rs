//! # FileSystem::Copy: copy a file or directory
//!
//! ## Contract
//!
//! - `Fn(Source: PathBuf, Target: PathBuf, Overwrite: bool) ->
//!   Action::Struct<Arc<dyn Writer::Trait>, Common::Enum, ()>`: builds an
//!   effect that calls `Writer::Trait::Copy(Source, Target, Overwrite)`.
//! - `MUST NOT` swallow a failure: the effect returns the provider's
//!   `Result<(), Common::Enum>` unchanged (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not perform the copy or decide what `Overwrite` means;
//!   `Writer::Trait` owns the operation and its error.

/// Builds an effect that copies a file or directory from `Source` to `Target`
/// through `Writer::Trait`.
///
/// # Errors
///
/// The returned effect resolves to `Common::Enum` when `Writer::Trait::Copy`
/// fails.
pub fn Fn(
	Source:PathBuf,

	Target:PathBuf,

	Overwrite:bool,
) -> Action::EffectActionRow<Arc<dyn Writer::ContractWriter>, Common::ErrorCommon, ()> {
	Action::EffectActionRow::New(Arc::new(move |Writer:Arc<dyn Writer::ContractWriter>| {
		let SourceClone = Source.clone();

		let TargetClone = Target.clone();

		Box::pin(async move {
			Writer.Copy(&SourceClone, &TargetClone, Overwrite).await
		})
	}))
}

use std::{path::PathBuf, sync::Arc};

use crate::{Effect::Action, Error::Common, FileSystem::Writer};
