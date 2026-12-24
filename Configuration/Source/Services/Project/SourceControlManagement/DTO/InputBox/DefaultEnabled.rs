//! # SourceControlManagement::DTO::InputBox::DefaultEnabled: serde default for `Enabled`
//!
//! ## Contract
//!
//! - `Fn() -> bool`: an input box is editable until the extension disables it.

/// Serde default for `Enabled`: an input box is editable until the extension
/// disables it.
pub(super) fn Fn() -> bool { true }
