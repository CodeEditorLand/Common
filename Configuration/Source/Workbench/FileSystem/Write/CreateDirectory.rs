//! # FileSystem::CreateDirectory: create a directory
//!
//! ## Contract
//!
//! - `Fn(Path: PathBuf, Recursive: bool) -> Action::EffectActionRow<Arc<dyn
//!   Writer::ContractWriter>, Common::Enum, ()>`: builds an effect that calls
//!   `Writer::ContractWriter::CreateDirectory(Path, Recursive)`.
//! - `MUST NOT` swallow a failure: the effect returns the provider's
//!   `Result<(), Common::Enum>` unchanged (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not create the directory or decide what `Recursive` means;
//!   `Writer::ContractWriter` owns the operation and its error.

/// Builds an effect that creates a directory at `Path` through
/// `Writer::ContractWriter`.
///
/// # Errors
///
/// The returned effect resolves to `Common::Enum` when
/// `Writer::ContractWriter::CreateDirectory` fails.
pub fn Fn(
	Path: PathBuf,

	Recursive: bool,
) -> Action::EffectActionRow<
	Arc<dyn Writer::ContractWriter>,
	Common::ErrorCommon,
	(),
> {
	Action::EffectActionRow::New(Arc::new(
		move |Writer: Arc<dyn Writer::ContractWriter>| {
			let PathClone = Path.clone();

			Box::pin(async move {
				Writer.CreateDirectory(&PathClone, Recursive).await
			})
		},
	))
}

use std::{path::PathBuf, sync::Arc};

use crate::{Effect::Action, Error::Common, FileSystem::Writer};
