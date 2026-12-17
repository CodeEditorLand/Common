//! # UserInterface Service
//!
//! ## What this is
//!
//! The module interface for the UserInterface service contract: the
//! `Provider` trait, its DTOs, and the `ShowInputBox`, `ShowMessage`,
//! `ShowOpenDialog`, `ShowQuickPick` and `ShowSaveDialog` constructors; it
//! declares the `UserInterface` namespace and its children.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `UserInterface::Provider`
//!   owns the UI contract and its refusals.
//! Schema index: `UserInterface` declares the `UserInterface` namespace and its
//! children.

// --- Trait Definition ---
/// Trait for showing dialogs, messages, quick picks, and input boxes.
pub mod Provider;

// --- Data Transfer Objects ---
/// DTOs for the UserInterface service.
pub mod DTO;

// --- Effect Constructors ---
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
