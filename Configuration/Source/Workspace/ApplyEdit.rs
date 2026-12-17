//! # Workspace::ApplyEdit: apply a batch edit across files
//!
//! ## What this is
//!
//! Declarative `Action::Struct` that applies a `WorkspaceEdit` batch (text
//! edits and file operations) through the `Workspace::EditApplier::Trait`
//! capability, resolving to `bool`.
//!
//! ## What it refuses
//!
//! - Nothing locally: `ApplyWorkSpaceEdit` returns the applier's own error
//!   through `Common::Enum`.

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
				Capability.ApplyWorkSpaceEdit(EditDTOClone).await
			})
		},
	))
}
