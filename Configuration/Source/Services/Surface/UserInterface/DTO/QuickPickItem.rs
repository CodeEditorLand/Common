//! # UserInterface::DTO::QuickPickItem: one selectable item in a quick pick
//!
//! ## Contract
//!
//! - `Struct` holds one item: `Label` (always serialized), plus the optional
//!   `Description`, `Detail`, `Picked`, `AlwaysShow`, `Kind`, `IconPath`,
//!   `Buttons`, `Tooltip`, `ResourceUri` and `Handle`.
//! - `MUST` serialize the fields `camelCase` and omit every `Option` field that
//!   is `None` (mechanism: `#[serde(rename_all = "camelCase")]` and
//!   `#[serde(skip_serializing_if = "Option::is_none")]`).
//! - `Kind` is the VS Code `QuickPickItemKind` wire discriminant (`"item"` or
//!   `"separator"`) and `MUST` serialize under the wire name `type`, which the
//!   Sky quick-input bridge reads (`Raw?.type === "separator"`); `IconPath`,
//!   `Buttons`, `Tooltip` and `ResourceUri` keep the shapes that bridge maps
//!   (`{ id }` ThemeIcon or URI components for icons, button DTOs with
//!   `handle`/`iconPath`/`iconPathDto`/`tooltip`/`location`, string or
//!   MarkdownString tooltips, URI components or strings for resources), and
//!   `Handle` is the host-assigned numeric item handle used to resolve
//!   active/selected items (mechanism: field types and `serde` renames).
//! - The six extended fields are additive: every one is `Option` and omitted
//!   while `None`, so an item built from only the historic fields serializes
//!   byte-identically. Rust struct literals must name the new fields or end
//!   with `..Default::default()` (mechanism: `Default` derive).
//!
//! ## Limits
//!
//! - Does not filter or order the list: the quick pick host owns matching and
//!   ordering.
//! - `Picked` and `AlwaysShow` are hints; this file does not enforce them.
//! - `IconPath`, `Buttons`, `Tooltip` and `ResourceUri` stay opaque `Value`s:
//!   this file declares no extra serde DTOs for the varying ThemeIcon, URI,
//!   markdown and button shapes and does not validate them.
//! - `Kind` is an open string rather than a closed enum, so an unknown kind
//!   round-trips instead of being refused; the host decides how to render it.

/// One selectable item in a quick pick list.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// The primary text label for the item.
	pub Label:String,

	/// An optional description shown in a separate column to the right of the
	/// label.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Description:Option<String>,

	/// An optional detail text shown underneath the label.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Detail:Option<String>,

	/// If `true`, this item will be initially selected.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Picked:Option<bool>,

	/// If `true`, this item will always be shown at the top of the list, even
	/// when filtering.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub AlwaysShow:Option<bool>,

	/// The item kind: `"item"` for a regular entry or `"separator"` for a
	/// section header (VS Code `QuickPickItemKind`). Serialized as `type`, the
	/// wire name the Sky quick-input bridge reads.
	#[serde(rename = "type", skip_serializing_if = "Option::is_none")]
	pub Kind:Option<String>,

	/// Optional icon: a ThemeIcon (`{ "id": "..." }`) or a URI component /
	/// `{ "dark", "light" }` pair, passed through as-is.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub IconPath:Option<Value>,

	/// Optional inline action buttons (button DTOs with `handle`,
	/// `iconPath`/`iconPathDto`, `tooltip`, `location`, `toggle`, ...).
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Buttons:Option<Vec<Value>>,

	/// Optional tooltip: a plain string or a MarkdownString-shaped object.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Tooltip:Option<Value>,

	/// Optional resource URI the item represents (serialized URI components
	/// or a URI string).
	#[serde(skip_serializing_if = "Option::is_none")]
	pub ResourceUri:Option<Value>,

	/// Optional host-assigned numeric item handle.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Handle:Option<u32>,
}

/// Wire-shape tests for the quick-pick item.
#[cfg(test)]
mod Test {
	/// Every extended field serialises under the wire name the Sky quick-input
	/// bridge reads (`type`, `iconPath`, `buttons`, `tooltip`, `resourceUri`,
	/// `handle`), alongside the historic camelCase fields.
	#[test]
	fn AllFieldsSerializeCamelCase() {
		let Item = Struct {
			Label:"main.rs".to_string(),

			Description:Some("src".to_string()),

			Detail:Some("Modified".to_string()),

			Picked:Some(true),

			AlwaysShow:Some(true),

			Kind:Some("item".to_string()),

			IconPath:Some(serde_json::json!({ "id": "file-code" })),

			Buttons:Some(vec![
				serde_json::json!({ "handle": 3, "iconPathDto": { "id": "gear" }, "tooltip": "Configure" }),
			]),

			Tooltip:Some(serde_json::json!("Open the file")),

			ResourceUri:Some(
				serde_json::json!({ "scheme": "file", "path": "/w/main.rs" }),
			),

			Handle:Some(7),
		};

		let Json = serde_json::to_value(&Item).expect("serialise");

		assert_eq!(Json["label"], "main.rs");

		assert_eq!(Json["description"], "src");

		assert_eq!(Json["detail"], "Modified");

		assert_eq!(Json["picked"], true);

		assert_eq!(Json["alwaysShow"], true);

		assert_eq!(Json["type"], "item");

		assert_eq!(Json["iconPath"]["id"], "file-code");

		assert_eq!(Json["buttons"][0]["handle"], 3);

		assert_eq!(Json["buttons"][0]["tooltip"], "Configure");

		assert_eq!(Json["tooltip"], "Open the file");

		assert_eq!(Json["resourceUri"]["scheme"], "file");

		assert_eq!(Json["handle"], 7);

		assert_eq!(Json.as_object().expect("object").len(), 11);

		assert!(!Json.as_object().expect("object").contains_key("kind"));
	}

	/// A default item serialises only its always-present `label`: every
	/// optional field, historic and extended, is omitted while `None`.
	#[test]
	fn NoneFieldsAreOmitted() {
		let Json = serde_json::to_value(&Struct::default()).expect("serialise");

		assert_eq!(Json, serde_json::json!({ "label": "" }));

		assert_eq!(Json.as_object().expect("object").len(), 1);
	}

	/// An item built from only the historic fields serialises exactly those
	/// fields: the extension is additive on the wire.
	#[test]
	fn HistoricItemWireShapeIsUnchanged() {
		let Item = Struct {
			Label:"Plain".to_string(),

			Description:Some("Desc".to_string()),

			Detail:None,

			Picked:Some(false),

			AlwaysShow:Some(false),

			..Default::default()
		};

		let Json = serde_json::to_value(&Item).expect("serialise");

		assert_eq!(
			Json,
			serde_json::json!({
				"label": "Plain",
				"description": "Desc",
				"picked": false,
				"alwaysShow": false,
			})
		);
	}

	/// The extended fields deserialise from the ext-host shape: `type` fills
	/// `Kind`, the ThemeIcon, button list, tooltip object, resource URI and
	/// numeric handle round-trip unchanged.
	#[test]
	fn ExtendedFieldsRoundTrip() {
		let Wire = r#"{
			"label": "Group",
			"type": "separator",
			"iconPath": { "id": "sync~spin" },
			"buttons": [{ "handle": 2, "iconPathDto": { "id": "gear" }, "tooltip": "Configure", "location": 1 }],
			"tooltip": { "value": "**Group**", "isTrusted": false },
			"resourceUri": { "scheme": "file", "path": "/w/a.rs" },
			"handle": 9
		}"#;

		let Decoded:Struct = serde_json::from_str(Wire).expect("deserialise");

		assert_eq!(Decoded.Label, "Group");

		assert_eq!(Decoded.Kind.as_deref(), Some("separator"));

		assert_eq!(
			Decoded.IconPath,
			Some(serde_json::json!({ "id": "sync~spin" }))
		);

		assert_eq!(Decoded.Buttons.as_ref().map(Vec::len), Some(1));

		assert_eq!(
			Decoded.Tooltip,
			Some(
				serde_json::json!({ "value": "**Group**", "isTrusted": false })
			)
		);

		assert_eq!(
			Decoded.ResourceUri,
			Some(serde_json::json!({ "scheme": "file", "path": "/w/a.rs" }))
		);

		assert_eq!(Decoded.Handle, Some(9));

		let Json = serde_json::to_value(&Decoded).expect("serialise");

		assert_eq!(Json["type"], "separator");

		assert_eq!(Json["handle"], 9);
	}

	/// A separator is just a label plus `type: "separator"`; a historic
	/// `{"label": ...}` payload decodes with every extended field `None`.
	#[test]
	fn SeparatorAndAbsentFieldsDecode() {
		let Separator:Struct =
			serde_json::from_str(r#"{"label":"Recent","type":"separator"}"#)
				.expect("deserialise separator");

		assert_eq!(Separator.Kind.as_deref(), Some("separator"));

		assert_eq!(Separator.Handle, None);

		assert_eq!(Separator.Buttons, None);

		let Plain:Struct =
			serde_json::from_str(r#"{"label":"Plain"}"#).expect("deserialise");

		assert_eq!(Plain.Kind, None);

		assert_eq!(Plain.IconPath, None);

		assert_eq!(Plain.Buttons, None);

		assert_eq!(Plain.Tooltip, None);

		assert_eq!(Plain.ResourceUri, None);

		assert_eq!(Plain.Handle, None);
	}

	/// Malformed typed extended values are refused rather than coerced: a
	/// numeric `type`, a non-array `buttons` and a non-unsigned-integer
	/// `handle` all fail. The opaque `Value` fields (`iconPath`, `tooltip`,
	/// `resourceUri`) intentionally accept any JSON value and are not listed.
	#[test]
	fn MalformedExtendedFieldsAreRefused() {
		for Bad in [
			r#"{"label":"x","type":5}"#,
			r#"{"label":"x","buttons":"gear"}"#,
			r#"{"label":"x","handle":"7"}"#,
			r#"{"label":"x","handle":-1}"#,
			r#"{"label":"x","handle":7.5}"#,
		] {
			assert!(
				serde_json::from_str::<Struct>(Bad).is_err(),
				"expected refusal for {Bad}"
			);
		}
	}

	use super::Struct;
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
