//! # FileSystem::WriteFileBytes: write raw bytes to a file
//!
//! ## Contract
//!
//! - `Fn(Path: PathBuf, Content: Vec<u8>, Create: bool, Overwrite: bool) ->
//!   Action::EffectActionRow<Arc<dyn Writer::ContractWriter>, Common::Enum,
//!   ()>`: builds an effect that calls `Writer::ContractWriter::WriteFile(Path,
//!   Content, Create, Overwrite)`.
//! - `MUST NOT` swallow a failure: the effect returns the provider's
//!   `Result<(), Common::Enum>` unchanged (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not write the file or decide what `Create` and `Overwrite` mean;
//!   `Writer::ContractWriter` owns the operation and its error.

/// Builds an effect that writes `Content` to the file at `Path` through
/// `Writer::ContractWriter`.
///
/// # Errors
///
/// The returned effect resolves to `Common::Enum` when
/// `Writer::ContractWriter::WriteFile` fails.
pub fn Fn(
	Path: PathBuf,

	Content: Vec<u8>,

	Create: bool,

	Overwrite: bool,
) -> Action::EffectActionRow<
	Arc<dyn Writer::ContractWriter>,
	Common::ErrorCommon,
	(),
> {
	Action::EffectActionRow::New(Arc::new(
		move |Writer: Arc<dyn Writer::ContractWriter>| {
			let PathClone = Path.clone();

			let ContentClone = Content.clone();

			Box::pin(async move {
				Writer
					.WriteFile(&PathClone, ContentClone, Create, Overwrite)
					.await
			})
		},
	))
}

use std::{path::PathBuf, sync::Arc};

use crate::{Effect::Action, Error::Common, FileSystem::Writer};
