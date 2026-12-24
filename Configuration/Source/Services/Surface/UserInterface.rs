//! # UserInterface: the UserInterface service namespace
//!
//! ## Contract
//!
//! - Declares the `UserInterface` namespace and its children: `Provider`, `DTO`
//!   and the effect constructors `ShowInputBox`, `ShowMessage`,
//!   `ShowOpenDialog`, `ShowQuickPick` and `ShowSaveDialog`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `UserInterface::Provider` owns
//!   the UI contract and its refusals and `UserInterface::DTO` owns the DTO
//!   shapes.
//! Schema index: `UserInterface` declares the `UserInterface` namespace and its
//! children.

/// Trait for showing dialogs, messages, quick picks, and input boxes.
pub mod Provider;

/// DTOs for the UserInterface service.
pub mod DTO;

/// Effect constructor for showing an input box.
pub mod ShowInputBox;

/// Effect constructor for showing a message notification.
pub mod ShowMessage;

/// Effect constructor for showing an open-file dialog.
pub mod ShowOpenDialog;

/// Effect constructor for showing a quick pick list.
pub mod ShowQuickPick;

/// Effect constructor for showing a save-file dialog.
pub mod ShowSaveDialog;
