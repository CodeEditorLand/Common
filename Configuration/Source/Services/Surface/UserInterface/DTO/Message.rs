//! # UserInterface::DTO::Message: options for a user-facing message
//!
//! ## Contract
//!
//! - `Struct` holds the options for one message: `Title`, `IsModal`, `Detail`,
//!   `ItemList` (the action button titles), `UseCustom` and `NotificationID`.
//! - `MUST` serialize the fields `camelCase` and omit every `Option` field that
//!   is `None` (mechanism: `#[serde(rename_all = "camelCase")]` and
//!   `#[serde(skip_serializing_if = "Option::is_none")]`).
//! - `UseCustom` and `NotificationID` mirror the ext-host
//!   `MainThreadMessageOptions.useCustom` / `notificationId` fields. They are
//!   additive optional pass-through hints: `NotificationID` serializes under
//!   the exact wire name `notificationId`, and a message built without them
//!   serializes exactly as before (mechanism: `Option` + explicit
//!   `#[serde(rename = "notificationId")]`).
//!
//! ## Limits
//!
//! - Does not validate the message or choose a button: the UI provider owns
//!   both.
//! - `ItemList` carries button titles only: no identifiers and no callbacks.
//! - Does not render a custom notification or deduplicate by `NotificationID`:
//!   the host decides whether either hint has any effect.

/// All options for one message shown via `ShowMessage`.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// An optional title for the message dialog window.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Title:Option<String>,

	/// If `true`, the message will be modal, blocking interaction with the
	/// rest of the UI until it is dismissed.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub IsModal:Option<bool>,

	/// Optional, more detailed text to display in the message body.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Detail:Option<String>,

	/// A list of string titles for action buttons to display on the message.
	/// The selected button's title is returned by the `ShowMessage` effect.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub ItemList:Option<Vec<String>>,

	/// If `true`, the ext host asked for a custom notification renderer
	/// (VS Code `MainThreadMessageOptions.useCustom`).
	#[serde(skip_serializing_if = "Option::is_none")]
	pub UseCustom:Option<bool>,

	/// Optional identifier correlating the notification with its ext-host
	/// source (VS Code `MainThreadMessageOptions.notificationId`). Serialized
	/// under the exact wire name `notificationId`.
	#[serde(
		rename = "notificationId",
		skip_serializing_if = "Option::is_none"
	)]
	pub NotificationID:Option<String>,
}

/// Wire-shape tests for the message options.
#[cfg(test)]
mod Test {
	/// Every option serialises under its camelCase wire name; the ext-host
	/// hints use `useCustom` and `notificationId`.
	#[test]
	fn AllOptionsSerializeCamelCase() {
		let Options = Struct {
			Title:Some("Heads up".to_string()),

			IsModal:Some(true),

			Detail:Some("Something happened".to_string()),

			ItemList:Some(vec!["Retry".to_string(), "Dismiss".to_string()]),

			UseCustom:Some(true),

			NotificationID:Some("notif-42".to_string()),
		};

		let Json = serde_json::to_value(&Options).expect("serialise");

		assert_eq!(Json["title"], "Heads up");

		assert_eq!(Json["isModal"], true);

		assert_eq!(Json["detail"], "Something happened");

		assert_eq!(Json["itemList"], serde_json::json!(["Retry", "Dismiss"]));

		assert_eq!(Json["useCustom"], true);

		assert_eq!(Json["notificationId"], "notif-42");

		assert_eq!(Json.as_object().expect("object").len(), 6);

		assert!(
			!Json.as_object().expect("object").contains_key("notificationID")
		);
	}

	/// A default options value serialises to `{}`: every field is omitted
	/// while `None`.
	#[test]
	fn NoneOptionsAreOmitted() {
		let Json =
			serde_json::to_string(&Struct::default()).expect("serialise");

		assert_eq!(Json, "{}");
	}

	/// A message built from only the historic fields serialises exactly those
	/// fields: the two ext-host hints are additive on the wire.
	#[test]
	fn HistoricMessageWireShapeIsUnchanged() {
		let Options = Struct {
			Title:Some("Title".to_string()),

			Detail:Some("Detail".to_string()),

			..Default::default()
		};

		let Json = serde_json::to_value(&Options).expect("serialise");

		assert_eq!(
			Json,
			serde_json::json!({ "title": "Title", "detail": "Detail" })
		);
	}

	/// The ext-host `useCustom` / `notificationId` hints deserialise into the
	/// DTO, and absent hints stay `None`.
	#[test]
	fn ExtHostHintsRoundTrip() {
		let Decoded:Struct = serde_json::from_str(
			r#"{"detail":"Done","useCustom":false,"notificationId":"ext-7"}"#,
		)
		.expect("deserialise");

		assert_eq!(Decoded.Detail.as_deref(), Some("Done"));

		assert_eq!(Decoded.UseCustom, Some(false));

		assert_eq!(Decoded.NotificationID.as_deref(), Some("ext-7"));

		let Absent:Struct = serde_json::from_str(r#"{"detail":"Done"}"#)
			.expect("deserialise historic payload");

		assert_eq!(Absent.UseCustom, None);

		assert_eq!(Absent.NotificationID, None);

		let Json = serde_json::to_value(&Decoded).expect("serialise");

		assert_eq!(Json["useCustom"], false);

		assert_eq!(Json["notificationId"], "ext-7");
	}

	/// Non-boolean `useCustom` and non-string `notificationId` are refused
	/// rather than coerced.
	#[test]
	fn MalformedExtHostHintsAreRefused() {
		for Bad in [
			r#"{"useCustom":"yes"}"#,
			r#"{"useCustom":1}"#,
			r#"{"notificationId":7}"#,
			r#"{"notificationId":true}"#,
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
