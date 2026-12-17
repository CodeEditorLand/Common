//! # Webview::DTO::ContentOptions: a webview's content and security settings
//!
//! ## What this is
//!
//! The serializable content and security options of a Webview, sent from
//! Cocoon to Mountain at creation: command URIs, scripts, forms, port mappings
//! and local resource roots.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct; the webview host
//!   owns sandbox enforcement.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The content and security options of a Webview.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// Enables the use of `vscode:command:` URIs within the Webview.
	#[serde(rename = "enableCommandUris")]
	pub EnableCommandURIs:Option<bool>,

	/// Enables the execution of scripts within the Webview.
	pub EnableScripts:Option<bool>,

	/// Enables the use of HTML forms within the Webview.
	pub EnableForms:Option<bool>,

	/// An optional array of port mappings for forwarding traffic from the
	/// Webview to the extension host. Serialized
	/// `Vec<{ webviewPort: number, extensionHostPort: number }>`.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub PortMapping:Option<Value>,

	/// An optional array of URIs that define the root paths from which the
	/// Webview is allowed to load local resources. Serialized
	/// `Vec<URIComponents>`.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub LocalResourceRoots:Option<Value>,
}
