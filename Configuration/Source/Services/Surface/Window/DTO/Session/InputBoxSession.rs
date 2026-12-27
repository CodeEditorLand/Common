//! # Window::DTO::Session::InputBoxSession: The observable state of a live input-box controller session
//!
//! ## Contract
//!
//! - `Struct` is the observable state of a live input-box controller session
//!   (`window.createInputBox`): `ID`, `Value`, `Title`, `PlaceHolder`,
//!   `Prompt`, `Password`, `ValidationMessage`, `Severity`, plus the optional
//!   live-controller `ValueSelection` and `Busy`.
//! - `ValueSelection` is the current `[start, end]` character-offset pair (VS
//!   Code `InputBox.valueSelection`) and serializes as a two-number JSON array
//!   under `valueSelection`; `Busy` is the controller's busy flag and
//!   serializes as a boolean under `busy`. Both are additive `Option` fields
//!   and omitted while `None`, so a snapshot without them keeps the historic
//!   wire shape (mechanism: `#[serde(skip_serializing_if =
//!   "Option::is_none")]`).
//!
//! ## Limits
//!
//! - Does not clamp `ValueSelection` to `Value`: the controller owns the text
//!   and decides how an out-of-range selection is presented.
//! - Does not drive the input box: the window provider stores the snapshot and
//!   the Sky bridge applies it to the live widget.

/// The observable state of a live input-box controller session
/// (`window.createInputBox`).
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// The host-assigned session identifier.
	#[serde(rename = "id", alias = "iD")]
	pub ID:u32,

	/// The current value.
	pub Value:String,

	/// The session's title.
	pub Title:Option<String>,

	/// The session's placeholder.
	pub PlaceHolder:Option<String>,

	/// The session's prompt.
	pub Prompt:Option<String>,

	/// Whether the value is masked.
	pub Password:bool,

	/// The current validation message, when one is shown.
	pub ValidationMessage:Option<String>,

	/// The validation severity (VS Code `InputBoxValidationSeverity`).
	pub Severity:Option<u8>,

	/// The current selection range `[start, end]` (character offsets inside
	/// `Value`), or `None` when the session reports no selection.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub ValueSelection:Option<(u32, u32)>,

	/// Whether the input box is busy (for example while validating), or
	/// `None` when the session reports no busy flag.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Busy:Option<bool>,
}

/// Wire-shape tests for the live input-box session state.
#[cfg(test)]
mod Test {
	/// The live-controller fields serialise under `valueSelection` (a
	/// two-number array) and `busy` alongside the historic camelCase fields.
	#[test]
	fn LiveControllerFieldsSerializeCamelCase() {
		let Session = Struct {
			ID:7,

			Value:"hello".to_string(),

			Title:Some("Name".to_string()),

			PlaceHolder:Some("Type a name".to_string()),

			Prompt:Some("Pick a name".to_string()),

			Password:true,

			ValidationMessage:Some("Required".to_string()),

			Severity:Some(3),

			ValueSelection:Some((2, 5)),

			Busy:Some(true),
		};

		let Json = serde_json::to_value(&Session).expect("serialise");

		assert_eq!(Json["value"], "hello");

		assert_eq!(Json["password"], true);

		assert_eq!(Json["validationMessage"], "Required");

		assert_eq!(Json["valueSelection"], serde_json::json!([2, 5]));

		assert_eq!(Json["busy"], true);

		assert_eq!(Json.as_object().expect("object").len(), 10);
	}

	/// A default session omits `valueSelection` and `busy`: the new fields
	/// are additive on the wire while the eight historic fields stay present.
	#[test]
	fn OptionalControllerFieldsAreOmittedWhenNone() {
		let Json = serde_json::to_value(&Struct::default()).expect("serialise");

		let Object = Json.as_object().expect("object");

		assert!(!Object.contains_key("valueSelection"));

		assert!(!Object.contains_key("busy"));

		assert_eq!(Object.len(), 8);
	}

	/// The extended fields round-trip through serde; `busy: false` and a
	/// zero-length selection are values, not absences.
	#[test]
	fn LiveControllerFieldsRoundTrip() {
		let Session = Struct {
			ID:1,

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
				ID:4,

				Value:"typed".to_string(),

				Password:true,

				..Default::default()
			})
			.expect("serialise historic"),
		)
		.expect("deserialise historic");

		assert_eq!(Decoded.ID, 4);

		assert_eq!(Decoded.Value, "typed");

		assert_eq!(Decoded.Password, true);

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
