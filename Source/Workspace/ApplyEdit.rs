//! # Workspace::ApplyEdit: apply a batch edit across files
//!
//! Defines the `Action::Struct` for applying a complex, multi-file workspace
//! edit.
//!
//! Exports: `Fn`.

use std::sync::Arc;

use super::EditApplier;
use crate::{DTO::WorkspaceEdit, Effect::Action, Error::Common};

/// Creates an effect that, when executed, will apply a `WorkspaceEdit` to the
/// workspace.
/// A `WorkspaceEdit` is a batch of operations that can include text edits to
/// multiple files and filesystem operations like creating, deleting, or
/// renaming files. This effect uses the dedicated
/// `Workspace::EditApplier::Trait` capability.
///
/// # Parameters
/// * `EditDTO`: The `DTO::WorkspaceEdit::Struct` representing the batch of
///   edits to apply.
///
/// # Returns
/// An `Action::Struct` that resolves with a `bool` indicating whether the
/// entire edit was applied successfully.
pub fn Fn(
	EditDTO:WorkspaceEdit::Struct,
) -> Action::Struct<Arc<dyn EditApplier::Trait>, Common::Enum, bool> {
	Action::Struct::New(Arc::new(
		move |Capability:Arc<dyn EditApplier::Trait>| {
			let EditDTOClone = EditDTO.clone();

			Box::pin(async move {
				Capability.ApplyWorkspaceEdit(EditDTOClone).await
			})
		},
	))
}
