//! # Workspace::EditApplier: apply a batch edit
//!
//! ## What this is
//!
//! The abstract service contract for an environment component that can apply a
//! workspace edit: text edits across many files plus file operations.
//!
//! ## Why it exists
//!
//! A workspace edit is potentially transactional. Isolating the applier means
//! one place owns ordering, rollback and partial success.
//!
//! ## What it refuses
//!
//! - A per-file success: the contract reports one outcome for the whole batch.
//! - A silent partial: `false` is a legitimate answer and means "not fully
//!   applied".
//!
//! Exports: `Trait`.

use async_trait::async_trait;

use crate::DTO::WorkspaceEdit;
use crate::{
	Environment,
	Error::Common,
};

/// An abstract service contract for an environment component that can apply a
/// `WorkspaceEdit`.
///
/// A `WorkspaceEdit` is a complex, potentially transactional operation that can
/// include text edits to multiple files, as well as file system operations like
/// creating, deleting, or renaming files. This trait isolates the logic
/// of applying such edits.
#[async_trait]
pub trait Trait: Environment::Trait + Send + Sync {
	/// Applies the given workspace edit to the workspace.
	///
	/// # Parameters
	/// * `EditDTO`: The DTO representing the batch of edits to apply.
	///
	/// # Returns
	/// A `Result` indicating whether the entire edit was applied
	/// successfully. A `false` value may indicate a partial success or a user
	/// cancellation of one of the steps.
	async fn ApplyWorkspaceEdit(
		&self,

		EditDTO:WorkspaceEdit::Struct,
	) -> Result<bool, Common::Enum>;
}
