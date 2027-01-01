//! # FileSystem::ReadDirectory: list directory entries
//!
//! ## Contract
//!
//! - `Fn(Path: PathBuf) -> Action::EffectActionRow<Arc<dyn
//!   Reader::ContractReader>, Common::Enum, Vec<(String,
//!   Type::ContractDTOEnum)>>`: builds an effect that calls
//!   `Reader::ContractReader::ReadDirectory(Path)`.
//! - `MUST NOT` swallow a failure: the effect returns the provider's
//!   `Result<Vec<(String, Type::ContractDTOEnum)>, Common::Enum>` unchanged
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not order, filter or recurse into entries; `Reader::ContractReader`
//!   owns the operation and its error.

/// Builds an effect that reads the entries of the directory at `Path` through
/// `Reader::ContractReader`.
///
/// # Errors
///
/// The returned effect resolves to `Common::Enum` when
/// `Reader::ContractReader::ReadDirectory` fails.
pub fn Fn(
	Path: PathBuf,
) -> Action::EffectActionRow<
	Arc<dyn Reader::ContractReader>,
	Common::ErrorCommon,
	Vec<(String, Type::ContractDTOEnum)>,
> {
	Action::EffectActionRow::New(Arc::new(
		move |Reader: Arc<dyn Reader::ContractReader>| {
			let PathClone = Path.clone();

			Box::pin(async move { Reader.ReadDirectory(&PathClone).await })
		},
	))
}

use std::{path::PathBuf, sync::Arc};

use crate::{
	Effect::Action,
	Error::Common,
	FileSystem::{DTO::Type, Reader},
};
