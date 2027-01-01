//! # TreeView::DTO::Options: a tree view's configuration
//!
//! ## Contract
//!
//! - `DTOOptionsRow` is the camelCase-serialized configuration of a registered
//!   tree view: `CanSelectMany`, `HasHandleDrag` and `HasHandleDrop`.
//! - `MUST` default a missing field to `false` on deserialize
//!   (`#[serde(default)]`).
//!
//! ## Limits
//!
//! - The struct has no Rust `Default` implementation; only deserialization
//!   supplies the `false` defaults.
//! - Nothing at this level: it is a serializable data struct; the tree view
//!   provider owns registration validation.

/// The configuration options of a registered tree view.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DTOOptionsRow {
	/// Whether multiple items may be selected at once.
	#[serde(default)]
	pub CanSelectMany: bool,

	/// Whether items can be dragged by their handle.
	#[serde(default)]
	pub HasHandleDrag: bool,

	/// Whether items can be dropped onto by handle.
	#[serde(default)]
	pub HasHandleDrop: bool,
}

use serde::{Deserialize, Serialize};
