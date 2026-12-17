//! # TreeView::DTO::Options: a tree view's configuration
//!
//! ## What this is
//!
//! The configuration options of a tree view registered by an extension:
//! `CanSelectMany`, `HasHandleDrag` and `HasHandleDrop` (all default false).
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct; the tree view
//!   provider owns registration validation.

use serde::{Deserialize, Serialize};

/// The configuration options of a registered tree view.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	#[serde(default)]
	pub CanSelectMany:bool,

	#[serde(default)]
	pub HasHandleDrag:bool,

	#[serde(default)]
	pub HasHandleDrop:bool,
}
