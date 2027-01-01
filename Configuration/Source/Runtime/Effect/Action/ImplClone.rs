//! # Effect::Action::ImplClone: clones the action by cloning the Arc pointer

impl<TCapability, TError, TOutput> Clone
	for super::EffectActionRow<TCapability, TError, TOutput>
{

	/// Clones the action. This is a cheap operation as it only clones the
	/// `Arc` pointer to the underlying function.
	fn clone(&self) -> Self {
		super::EffectActionRow { Function:Arc::clone(&self.Function) }
	}
}

use std::sync::Arc;
