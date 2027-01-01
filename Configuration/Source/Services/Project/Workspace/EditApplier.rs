//! # Workspace::EditApplier: apply a batch edit
//!
//! ## Contract
//!
//! - `ApplyWorkSpaceEdit(EditDTO) -> Result<bool, Common::Enum>`: applies a
//!   workspace edit (text edits across many files plus file operations) and
//!   reports one outcome for the whole batch.
//! - `MUST` report `Ok(false)` for a batch that was not fully applied; `false`
//!   is a legitimate answer, not an error (mechanism: `Result<bool,
//!   Common::Enum>`).
//!
//! ## Limits
//!
//! - Does not report which file failed or how much of the batch landed.
//! - Does not guarantee rollback: `false` means "not fully applied".
//!
//! Because: a workspace edit spans many files, so one applier owns the outcome
//! for the whole batch.

/// The contract for an environment component that applies a `WorkspaceEdit`.
///
/// A `WorkspaceEdit` can include text edits to multiple files, as well as file
/// system operations like creating, deleting, or renaming files. This trait
/// isolates the logic of applying such edits.
#[async_trait]
pub trait WorkspaceEditApplier:
	Environment::RuntimeEnvironment + Send + Sync {
	/// Applies the given workspace edit to the workspace.
	///
	/// # Parameters
	/// * `EditDTO`: The DTO representing the batch of edits to apply.
	///
	/// # Returns
	/// A `Result` indicating whether the entire edit was applied
	/// successfully. A `false` value may indicate a partial success or a user
	/// cancellation of one of the steps.
	///
	/// # Errors
	///
	/// Returns `Err(Common::Enum)` when the applier cannot attempt the batch.
	async fn ApplyWorkSpaceEdit(
		&self,

		EditDTO: DTO::RuntimeDTO,
	) -> Result<bool, Common::ErrorCommon>;
}

use async_trait::async_trait;

use crate::{DTO, Environment, Error::Common};
