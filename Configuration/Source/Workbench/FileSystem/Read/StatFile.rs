//! # FileSystem::StatFile: read entry metadata
//!
//! ## Contract
//!
//! - `Fn(Path: PathBuf) -> Action::Struct<Arc<dyn Reader::Trait>, Common::Enum,
//!   Stat::Struct>`: builds an effect that calls
//!   `Reader::Trait::StatFile(Path)`.
//! - `MUST NOT` swallow a failure: the effect returns the provider's
//!   `Result<Stat::Struct, Common::Enum>` unchanged (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not perform the `stat` or follow symbolic links; `Reader::Trait` owns
//!   the operation and its error.

/// Builds an effect that reads metadata for `Path` through `Reader::Trait`.
///
/// # Errors
///
/// The returned effect resolves to `Common::Enum` when
/// `Reader::Trait::StatFile` fails.
pub fn Fn(
	Path:PathBuf,
) -> Action::EffectActionRow<Arc<dyn Reader::ContractReader>, Common::ErrorCommon, Stat::DTOStat> {
	Action::EffectActionRow::New(Arc::new(move |Reader:Arc<dyn Reader::ContractReader>| {
		let PathClone = Path.clone();

		Box::pin(async move { Reader.StatFile(&PathClone).await })
	}))
}

use std::{path::PathBuf, sync::Arc};

use crate::{
	Effect::Action,
	Error::Common,
	FileSystem::{DTO::Stat, Reader},
};
