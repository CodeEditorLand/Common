//! # Window::DTO::Session::QuickPickSession: The observable state of a live quick-pick controller session
//!
//! ## Contract
//!
//! - `Struct` is the observable state of a live quick-pick controller session
//!   (`window.createQuickPick`): `ID`, `Items`, `ActiveItems`, `SelectedItems`,
//!   `Value`, `Title`, `PlaceHolder`, `CanSelectMany`, `ValidationMessage`,
//!   `Severity`, plus the optional live-controller `ValueSelection` and `Busy`.
//! - `ValueSelection` is the current `[start, end]` character-offset pair (VS
//!   Code `QuickPick.valueSelection`) and serializes as a two-number JSON array
//!   under `valueSelection`; `Busy` is the controller's busy flag and
//!   serializes as a boolean under `busy`. Both are additive `Option` fields
//!   and omitted while `None`, so a snapshot without them keeps the historic
//!   wire shape (mechanism: `#[serde(skip_serializing_if =
//!   "Option::is_none")]`).
//!
//! ## Limits
//!
//! - Does not clamp `ValueSelection` to `Value`: the controller owns the filter
//!   text and decides how an out-of-range selection is presented.
//! - Does not drive the quick pick: the window provider stores the snapshot and
//!   the Sky bridge applies it to the live widget.

/// The observable state of a live quick-pick controller session
/// (`window.createQuickPick`).
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// The host-assigned session identifier.
	#[serde(rename = "id", alias = "iD")]
	pub ID:u32,

	/// The session's items, opaque because each item kind has its own shape.
	pub Items:Vec<Value>,

	/// The identifiers of the active items.
	pub ActiveItems:Vec<String>,

	/// The identifiers of the selected items.
	pub SelectedItems:Vec<String>,

	/// The current filter value.
	pub Value:String,

	/// The session's title.
	pub Title:Option<String>,

	/// The session's placeholder.
	pub PlaceHolder:Option<String>,

	/// Whether more than one item may be selected.
	pub CanSelectMany:bool,

	/// The current validation message, when one is shown.
	pub ValidationMessage:Option<String>,

	/// The validation severity (VS Code `QuickPickItemSeverity`).
	pub Severity:Option<u8>,

	/// The current selection range `[start, end]` (character offsets inside
	/// `Value`), or `None` when the session reports no selection.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub ValueSelection:Option<(u32, u32)>,

	/// Whether the quick pick is busy (for example while loading items), or
	/// `None` when the session reports no busy flag.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Busy:Option<bool>,
}

/// Wire-shape tests for the live quick-pick session state.
#[cfg(test)]
mod Test {
	/// The live-controller fields serialise under `valueSelection` (a
	/// two-number array) and `busy` alongside the historic camelCase fields.
	#[test]
	fn LiveControllerFieldsSerializeCamelCase() {
		let Session = Struct {
			ID:9,

			Items:vec![serde_json::json!({"label": "One"})],

			ActiveItems:vec!["one".to_string()],

			SelectedItems:vec!["two".to_string()],

			Value:"o".to_string(),

			Title:Some("Choose".to_string()),

			PlaceHolder:Some("Pick an item".to_string()),

			CanSelectMany:true,

			ValidationMessage:Some("Required".to_string()),

			Severity:Some(2),

			ValueSelection:Some((1, 3)),

			Busy:Some(true),
		};

		let Json = serde_json::to_value(&Session).expect("serialise");

		assert_eq!(Json["value"], "o");

		assert_eq!(Json["activeItems"], serde_json::json!(["one"]));

		assert_eq!(Json["selectedItems"], serde_json::json!(["two"]));

		assert_eq!(Json["canSelectMany"], true);

		assert_eq!(Json["placeHolder"], "Pick an item");

		assert_eq!(Json["validationMessage"], "Required");

		assert_eq!(Json["valueSelection"], serde_json::json!([1, 3]));

		assert_eq!(Json["busy"], true);

		assert_eq!(Json.as_object().expect("object").len(), 12);
	}

	/// A default session omits `valueSelection` and `busy`: the new fields
	/// are additive on the wire while the ten historic fields stay present.
	#[test]
	fn OptionalControllerFieldsAreOmittedWhenNone() {
		let Json = serde_json::to_value(&Struct::default()).expect("serialise");

		let Object = Json.as_object().expect("object");

		assert!(!Object.contains_key("valueSelection"));

		assert!(!Object.contains_key("busy"));

		assert_eq!(Object.len(), 10);
	}

	/// The extended fields round-trip through serde; `busy: false` and a
	/// zero-length selection are values, not absences.
	#[test]
	fn LiveControllerFieldsRoundTrip() {
		let Session = Struct {
			ID:2,

			Value:"abc".to_string(),

			ValueSelection:Some((1, 1)),

			Busy:Some(false),

			..Default::default()
		};

		let Json = serde_json::to_value(&Session).expect("serialise");

		assert_eq!(Json["valueSelection"], serde_json::json!([1, 1]));

		assert_eq!(Json["busy"], false);

		let Decoded:Struct = serde_json::from_value(Json).expect("deserialise");

		assert_eq!(Decoded, Session);
	}

	/// A historic snapshot without the new keys decodes with both new fields
	/// `None`; the stored fields are preserved.
	#[test]
	fn AbsentLiveControllerFieldsStayNone() {
		let Decoded:Struct = serde_json::from_value(
			serde_json::to_value(&Struct {
				ID:3,

				Value:"typed".to_string(),

				CanSelectMany:true,

				..Default::default()
			})
			.expect("serialise historic"),
		)
		.expect("deserialise historic");

		assert_eq!(Decoded.ID, 3);

		assert_eq!(Decoded.Value, "typed");

		assert_eq!(Decoded.CanSelectMany, true);

		assert_eq!(Decoded.ValueSelection, None);

		assert_eq!(Decoded.Busy, None);
	}

	/// `valueSelection` is an ordered unsigned pair and `busy` is a boolean:
	/// wrong shapes, negative/fractional offsets and non-boolean flags are
	/// refused rather than coerced.
	#[test]
	fn MalformedLiveControllerFieldsAreRefused() {
		let Base = serde_json::to_value(&Struct::default()).expect("base");

		for (Key, Bad) in [
			("valueSelection", serde_json::json!("2,5")),
			("valueSelection", serde_json::json!([2])),
			("valueSelection", serde_json::json!([2, 5, 7])),
			("valueSelection", serde_json::json!([-1, 5])),
			("valueSelection", serde_json::json!([2, 5.5])),
			("valueSelection", serde_json::json!([2, 4294967296u64])),
			("busy", serde_json::json!("yes")),
			("busy", serde_json::json!(1)),
		] {
			let mut Json = Base.clone();

			Json.as_object_mut().expect("object").insert(Key.to_string(), Bad);

			assert!(
				serde_json::from_value::<Struct>(Json).is_err(),
				"expected refusal for {Key}"
			);
		}
	}

	use super::Struct;
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

use crate::Utility::URLSerializationHelper;
