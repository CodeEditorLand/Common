//! # FileSystem::ReadFile: read a file's bytes
//!
//! ## Contract
//!
//! - `Fn(Path: PathBuf) -> Action::EffectActionRow<Arc<dyn
//!   Reader::ContractReader>, Common::Enum, Vec<u8>>`: builds an effect that
//!   calls `Reader::ContractReader::ReadFile(Path)`.
//! - `MUST NOT` swallow a failure: the effect returns the provider's
//!   `Result<Vec<u8>, Common::Enum>` unchanged (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not decode, validate or limit the file size; `Reader::ContractReader`
//!   owns the operation and its error.

/// Builds an effect that reads the entire contents of the file at `Path` into
/// a byte vector through `Reader::ContractReader`.
///
/// # Errors
///
/// The returned effect resolves to `Common::Enum` when
/// `Reader::ContractReader::ReadFile` fails.
pub fn Fn(
	Path: PathBuf,
) -> Action::EffectActionRow<
	Arc<dyn Reader::ContractReader>,
	Common::ErrorCommon,
	Vec<u8>,
> {
	Action::EffectActionRow::New(Arc::new(
		move |Reader: Arc<dyn Reader::ContractReader>| {
			let PathClone = Path.clone();

			Box::pin(async move { Reader.ReadFile(&PathClone).await })
		},
	))
}

use std::{path::PathBuf, sync::Arc};

use crate::{Effect::Action, Error::Common, FileSystem::Reader};
