//! # UserInterface::DTO::QuickPick: options for a quick pick list
//!
//! ## Contract
//!
//! - `Struct` holds the options for one quick pick: `Title`, `PlaceHolder`,
//!   `MatchOnDescription`, `MatchOnDetail`, `CanPickMany` and `IgnoreFocusOut`.
//! - `MUST` serialize the fields `camelCase` and omit every `Option` field that
//!   is `None` (mechanism: `#[serde(rename_all = "camelCase")]` and
//!   `#[serde(skip_serializing_if = "Option::is_none")]`).
//! - `MatchOnDescription` and `MatchOnDetail` are the VS Code
//!   `QuickPickOptions.matchOnDescription` / `matchOnDetail` flags that make
//!   the filter also match an item's `Description` / `Detail`.
//!
//! ## Limits
//!
//! - Does not carry the items themselves: the list is a separate argument of
//!   `ShowQuickPick` (`QuickPickItem::Struct`).
//! - Does not validate the options: the UI provider owns validation.

/// All options for one quick pick list.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// An optional title for the quick pick window.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Title:Option<String>,

	/// Placeholder text to show in the filter input box when it is empty.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub PlaceHolder:Option<String>,

	/// If `true`, the filter also matches each item's `Description`.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub MatchOnDescription:Option<bool>,

	/// If `true`, the filter also matches each item's `Detail`.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub MatchOnDetail:Option<bool>,

	/// If `true`, the user can select more than one item.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub CanPickMany:Option<bool>,

	/// If `true`, the quick pick will not close when it loses focus.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub IgnoreFocusOut:Option<bool>,
}

/// Wire-shape tests for the quick-pick options.
#[cfg(test)]
mod Test {
	/// Every option serialises under its camelCase wire name.
	#[test]
	fn AllOptionsSerializeCamelCase() {
		let Options = Struct {
			Title:Some("Pick one".to_string()),

			PlaceHolder:Some("Type to filter".to_string()),

			MatchOnDescription:Some(true),

			MatchOnDetail:Some(true),

			CanPickMany:Some(true),

			IgnoreFocusOut:Some(true),
		};

		let Json = serde_json::to_value(&Options).expect("serialise");

		assert_eq!(Json["title"], "Pick one");

		assert_eq!(Json["placeHolder"], "Type to filter");

		assert_eq!(Json["matchOnDescription"], true);

		assert_eq!(Json["matchOnDetail"], true);

		assert_eq!(Json["canPickMany"], true);

		assert_eq!(Json["ignoreFocusOut"], true);

		assert_eq!(Json.as_object().expect("object").len(), 6);
	}

	/// A default options value serialises to `{}`: every field is omitted
	/// while `None`.
	#[test]
	fn NoneOptionsAreOmitted() {
		let Json =
			serde_json::to_string(&Struct::default()).expect("serialise");

		assert_eq!(Json, "{}");
	}

	/// The ext-host `matchOnDescription` / `matchOnDetail` flags deserialise
	/// into the DTO, and an absent flag stays `None`.
	#[test]
	fn MatchFlagsRoundTrip() {
		let Decoded:Struct = serde_json::from_str(
			r#"{"title":"Pick","matchOnDescription":true,"matchOnDetail":false}"#,
		)
		.expect("deserialise");

		assert_eq!(Decoded.MatchOnDescription, Some(true));

		assert_eq!(Decoded.MatchOnDetail, Some(false));

		let Absent:Struct =
			serde_json::from_str(r#"{"title":"Pick"}"#).expect("deserialise");

		assert_eq!(Absent.MatchOnDescription, None);

		assert_eq!(Absent.MatchOnDetail, None);
	}

	/// A non-boolean match flag is refused rather than coerced.
	#[test]
	fn MalformedMatchFlagsAreRefused() {
		for Bad in [r#"{"matchOnDescription":"yes"}"#, r#"{"matchOnDetail":1}"#]
		{
			assert!(
				serde_json::from_str::<Struct>(Bad).is_err(),
				"expected refusal for {Bad}"
			);
		}
	}

	use super::Struct;
}

use serde::{Deserialize, Serialize};
