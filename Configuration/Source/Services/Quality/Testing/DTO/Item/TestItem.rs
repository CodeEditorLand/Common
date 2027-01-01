//! # Testing::DTO::Item::TestItem: One test item in the test tree

/// One test item in the test tree.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ItemTestItem {
	/// The item's identifier.
	#[serde(rename = "id", alias = "iD")]
	pub ID: String,

	/// The item's display label.
	pub Label: String,

	/// The item's URI, when it maps to a resource.
	#[serde(rename = "uri", alias = "uRI")]
	pub URI: Option<String>,

	/// The item's children.
	pub Children: Vec<super::TestItem::ItemTestItem>,

	/// The item's optional description.
	pub Description: Option<String>,

	/// The item's optional sort text.
	pub SortText: Option<String>,

	/// The item's optional range.
	pub Range: Option<Value>,

	/// The item's optional error.
	pub Error: Option<String>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
