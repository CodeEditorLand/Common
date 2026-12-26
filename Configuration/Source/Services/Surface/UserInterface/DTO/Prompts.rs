//! # UserInterface::DTO::Prompts: input box and quick-pick DTOs
//!
//! ## Contract
//!
//! - Declares the `Prompts` children of `DTO`: `InputBox`, `QuickPickItem` and
//!   `QuickPick`; each is read from `DTO/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the shapes.

/// DTO for input box options (prompt, placeholder, validation).
#[path = "InputBox.rs"]
pub mod InputBox;

/// DTO for a single quick pick item.
#[path = "QuickPickItem.rs"]
pub mod QuickPickItem;

/// DTO for quick pick options (placeholder, matchOnDescription, matchOnDetail).
#[path = "QuickPick.rs"]
pub mod QuickPick;
