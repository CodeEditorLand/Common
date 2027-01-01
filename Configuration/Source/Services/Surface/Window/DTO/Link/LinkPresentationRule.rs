//! # Window::DTO::Link::LinkPresentationRule: One link-presentation rule

/// One link-presentation rule.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LinkLinkPresentationRule {

	/// The identifier of the provider selected by this rule.
	#[serde(rename = "id", alias = "iD")]
	pub ID:String,

	/// The regular expression matched against the canonical URI string.
	#[serde(rename = "uriPattern", alias = "uRIPattern")]
	pub URIPattern:String,

	/// The semantic kind produced by the provider.
	pub Kind:String,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;

use url::Url;

use crate::Utility::URLSerializationHelper;
