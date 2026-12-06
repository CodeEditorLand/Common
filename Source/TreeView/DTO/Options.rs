//! # TreeView::DTO::Options: a tree view's configuration
//!
//! A struct that holds the configuration options for a tree view instance
//! registered by an extension.
//!
//! Exports: `Struct`.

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
