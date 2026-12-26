//! # Window::DTO::Link::LinkPresentationData: The presentation data for one resource link

/// The presentation data for one resource link.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Struct {

	/// The semantic presentation kind.
	pub Kind:String,

	/// The optional title.
	pub Title:Option<String>,

	/// The optional detail text.
	pub Detail:Option<String>,

	/// The optional reference text.
	pub Reference:Option<String>,

	/// The primary status.
	pub Status:Option<super::LinkPresentationStatus::Struct>,

	/// The secondary status.
	pub SecondaryStatus:Option<super::LinkPresentationStatus::Struct>,

	/// The optional change counts.
	pub Changes:Option<super::LinkPresentationChanges::Struct>,

	/// The optional tooltip.
	pub Tooltip:Option<String>,

	/// The optional ARIA label.
	pub AriaLabel:Option<String>,

	/// Whether the provider is still resolving the presentation.
	pub IsLoading:Option<bool>,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;

use url::Url;

use crate::Utility::URLSerializationHelper;
