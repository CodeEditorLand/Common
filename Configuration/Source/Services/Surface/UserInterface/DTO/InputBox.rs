//! # UserInterface::DTO::InputBox: options for a user input box
//!
//! ## Contract
//!
//! - `DTOInputBoxRowType` holds the options for one input box: `Title`,
//!   `PlaceHolder`, `Value`, `ValueSelection`, `Prompt`, `IsPassword` and
//!   `IgnoreFocusOut`.
//! - `MUST` serialize the fields `camelCase` and omit every `Option` field that
//!   is `None` (mechanism: `#[serde(rename_all = "camelCase")]` and
//!   `#[serde(skip_serializing_if = "Option::is_none")]`).
//! - `ValueSelection` carries the optional `[start, end]` character-offset pair
//!   that preselects a range of `Value` when the box opens (VS Code
//!   `InputBoxOptions.valueSelection`); it serialises as a two-number JSON
//!   array under `valueSelection` and refuses a non-pair or negative offset
//!   (mechanism: `Option<(u32, u32)>`).
//!
//! ## Limits
//!
//! - Does not validate the input: the UI provider owns validation.
//! - Does not mask the field itself: `IsPassword` is a flag the host reads.
//! - Does not clamp `ValueSelection` to the length of `Value`: the provider
//!   owns the text and decides how an out-of-range selection is presented.

/// All options for one user input box.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct DTOInputBoxRowType {
	/// An optional title for the input box window.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Title: Option<String>,

	/// Placeholder text to show in the input field when it is empty.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub PlaceHolder: Option<String>,

	/// An initial value to populate in the input field.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Value: Option<String>,

	/// The initial selection range `[start, end]` (character offsets inside
	/// `Value`), or `None` when the box opens without a selection.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub ValueSelection: Option<(u32, u32)>,

	/// A descriptive prompt message shown to the user.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Prompt: Option<String>,

	/// If `true`, the input will be masked (e.g., for passwords).
	#[serde(skip_serializing_if = "Option::is_none")]
	pub IsPassword: Option<bool>,

	/// If `true`, the input box will not close when it loses focus.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub IgnoreFocusOut: Option<bool>,
}

/// Wire-shape tests for the input-box options.
#[cfg(test)]
mod Test {
	/// Every option serialises under its camelCase wire name, and
	/// `ValueSelection` is a two-number array.
	#[test]
	fn AllOptionsSerializeCamelCase() {
		let Options = DTOInputBoxRowType {
			Title: Some("Name".to_string()),

			PlaceHolder: Some("Type a name".to_string()),

			Value: Some("hello".to_string()),

			ValueSelection: Some((2, 5)),

			Prompt: Some("Pick a name".to_string()),

			IsPassword: Some(true),

			IgnoreFocusOut: Some(true),
		};

		let JSON = serde_json::to_value(&Options).expect("serialise");

		assert_eq!(JSON["title"], "Name");

		assert_eq!(JSON["placeHolder"], "Type a name");

		assert_eq!(JSON["value"], "hello");

		assert_eq!(JSON["valueSelection"], serde_json::json!([2, 5]));

		assert_eq!(JSON["prompt"], "Pick a name");

		assert_eq!(JSON["isPassword"], true);

		assert_eq!(JSON["ignoreFocusOut"], true);

		assert!(JSON.as_object().is_some_and(|Object| Object.len() >= 1));
	}

	/// A default box serialises to `{}`: every option is omitted while `None`.
	#[test]
	fn NoneOptionsAreOmitted() {
		assert_eq!(
			serde_json::to_string(&DTOInputBoxRowType::default())
				.expect("serialise"),
			"{}"
		);
	}

	/// The wire `valueSelection` pair round-trips into the tuple field.
	#[test]
	fn ValueSelectionRoundTrips() {
		let Decoded: DTOInputBoxRowType =
			serde_json::from_str(r#"{"value":"hello","valueSelection":[2,5]}"#)
				.expect("deserialise");

		assert_eq!(Decoded.Value.as_deref(), Some("hello"));

		assert_eq!(Decoded.ValueSelection, Some((2, 5)));
	}

	/// An absent `valueSelection` stays `None`: the field is optional.
	#[test]
	fn AbsentValueSelectionStaysNone() {
		let Decoded: DTOInputBoxRowType =
			serde_json::from_str(r#"{"value":"hello"}"#).expect("deserialise");

		assert_eq!(Decoded.ValueSelection, None);
	}

	/// `valueSelection` is an ordered pair: a non-array, a wrong-length array
	/// or a negative/fractional offset is refused rather than coerced.
	#[test]
	fn MalformedValueSelectionIsRefused() {
		for Bad in [
			r#"{"valueSelection":"2,5"}"#,
			r#"{"valueSelection":[2]}"#,
			r#"{"valueSelection":[2,5,7]}"#,
			r#"{"valueSelection":[-1,5]}"#,
			r#"{"valueSelection":[2,5.5]}"#,
		] {
			assert!(
				serde_json::from_str::<DTOInputBoxRowType>(Bad).is_err(),
				"expected refusal for {Bad}"
			);
		}
	}

	use super::DTOInputBoxRowType;
}

use serde::{Deserialize, Serialize};
