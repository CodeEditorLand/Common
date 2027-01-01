//! # Workspace::ApplyEdit: apply a batch edit across files
//!
//! ## Contract
//!
//! - `Fn(EditDTO) -> Action::EffectActionRow<Arc<dyn
//!   EditApplier::WorkspaceEditApplier>, Common::Enum, bool>`: builds an effect
//!   that calls `EditApplier::WorkspaceEditApplier::ApplyWorkSpaceEdit` with
//!   `EditDTO` and resolves to whether the whole batch was applied.
//! - `MUST` clone `EditDTO` on every execution so the effect can be applied
//!   more than once (mechanism: `EditDTO.clone()` inside the closure).
//!
//! ## Limits
//!
//! - Does not validate or order the edits: `Workspace::EditApplier` owns the
//!   outcome of the batch.
//! - Does not execute the effect: the returned `Action::EffectActionRow` runs
//!   when the caller applies it with an applier.

/// Builds an effect that applies a `WorkspaceEdit` through
/// `EditApplier::WorkspaceEditApplier` and resolves to whether the whole batch
/// was applied.
///
/// A `WorkspaceEdit` is a batch of operations that can include text edits to
/// multiple files and filesystem operations like creating, deleting, or
/// renaming files.
///
/// # Parameters
/// * `EditDTO`: The `DTO::Struct` representing the batch of edits to apply.
///
/// # Returns
/// An `Action::EffectActionRow` that resolves with a `bool` indicating whether
/// the entire edit was applied successfully.
pub fn Fn(
	EditDTO: DTO::RuntimeDTO,
) -> Action::EffectActionRow<
	Arc<dyn EditApplier::WorkspaceEditApplier>,
	Common::ErrorCommon,
	bool,
> {
	Action::EffectActionRow::New(Arc::new(
		move |Capability: Arc<dyn EditApplier::WorkspaceEditApplier>| {
			let EditDTOClone = EditDTO.clone();

			Box::pin(async move {
				Capability.ApplyWorkSpaceEdit(EditDTOClone).await
			})
		},
	))
}

use std::sync::Arc;

use super::EditApplier;
use crate::{DTO, Effect::Action, Error::Common};
