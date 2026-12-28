//! # Probe::Gallery: the extension gallery configuration Mountain's gallery client reads
//!
//! ## Contract
//!
//! - `Service()`, `Item_URL()` and `Resource_URL_Template()`: the three
//!   `extensionsGallery` strings read once from the single authored product
//!   document `Element/Sky/Public/product.json` (embedded at compile time and
//!   parsed with `serde_json`). An absent or malformed document yields `""`
//!   rather than a panic.
//! - `Trusted_Signer_SHA256()`: the configured VSIX signer-certificate SHA-256
//!   pins (`extensionsGallery.trustedSignerSHA256`, a string or an array of
//!   64-hex strings). Empty when the product pins none; callers stay
//!   fail-closed on an empty list.
//! - `MUST` be the one owner of the gallery endpoints: `Mountain`'s
//!   `ExtensionManagement::Gallery` builds every endpoint from these functions,
//!   and Rest's build script emits the renderer boot fallback from the same
//!   product document. No gallery URL literal lives in this crate.
//!
//! ## Limits
//!
//! - The document is embedded at compile time: editing `product.json` rebuilds
//!   this crate because rustc tracks `include_str!`.
//! - Only the `extensionsGallery` object is exposed; the other product fields
//!   stay with their own owners (`Common::Generated::ProductIdentity`,
//!   `Mountain::ProductRouter`).
//!
//! Because: `Element/Sky/Public/product.json` is the single authored product
//! source that `Maintain Codegen Product`/`Identity` mirror into every build,
//! so a hand-copied gallery root in the probe drifts from the product manifest.

use std::sync::OnceLock;

/// The authored product document, the one source of the gallery endpoints.
const Product_JSON:&str =
	include_str!("../../../../../../Sky/Public/product.json");

/// The parsed `extensionsGallery` object of the authored product document.
fn Parsed() -> &'static serde_json::Map<String, serde_json::Value> {

	static GALLERY:OnceLock<serde_json::Map<String, serde_json::Value>> =
		OnceLock::new();

	GALLERY.get_or_init(|| {
		serde_json::from_str::<serde_json::Value>(Product_JSON)
			.ok()
			.and_then(|Product| Product.get("extensionsGallery").cloned())
			.and_then(|Gallery| Gallery.as_object().cloned())
			.unwrap_or_default()
	})
}

/// One string field of the gallery object, or `""` when absent.
fn Field(Name:&str) -> &'static str {

	Parsed().get(Name).and_then(serde_json::Value::as_str).unwrap_or("")
}

/// The gallery API root (`extensionsGallery.serviceUrl`).
pub fn Service() -> &'static str { Field("serviceUrl") }

/// The extension details page template (`extensionsGallery.itemUrl`).
pub fn Item_URL() -> &'static str { Field("itemUrl") }

/// The asset resource template (`extensionsGallery.resourceUrlTemplate`).
pub fn Resource_URL_Template() -> &'static str { Field("resourceUrlTemplate") }

/// The configured VSIX signer-certificate SHA-256 pins
/// (`extensionsGallery.trustedSignerSHA256`). A single string or an array of
/// strings is accepted; every other shape yields an empty list.
pub fn Trusted_Signer_SHA256() -> Vec<&'static str> {

	match Parsed().get("trustedSignerSHA256") {
		Some(serde_json::Value::String(Text)) => vec![Text.as_str()],

		Some(serde_json::Value::Array(Items)) => {
			Items.iter().filter_map(serde_json::Value::as_str).collect()
		},

		_ => Vec::new(),
	}
}
