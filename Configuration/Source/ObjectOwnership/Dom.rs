//! # Common::ObjectOwnership::Dom: stable keys and DOM handles derived from a family row
//!
//! ## Contract
//!
//! - `Key(Row, Id)`: canonical `<Family>:<Id>` registry key, identical to
//!   `Hosted::Object::Key::Key::Text`.
//! - `Dom_ID(Row, Id)`: `<Dom_Prefix><Id>` DOM handle for the family (for
//!   example `scm0`, `status.extensionMessage.foo`, `terminal-12`).
//! - `Parse_Dom_ID(Row, Handle)`: strips the family prefix and accepts the
//!   remainder only when `Validate_Id` accepts it.
//! - `Validate_Id(Row, Id)`: non-empty printable id text without path
//!   separators, matching the row's id shape.
//! - `Validate_Dom_Handle(Row, Id, Handle)`: `Handle` equals `Dom_ID(Row, Id)`.
//! - `Prefix_Is_Valid(Prefix)`: non-empty ASCII handle prefix.
//!
//! ## Limits
//!
//! - DOM handles are lexical conventions; the ledger records the association
//!   and audits observed handles; it does not query the DOM.

use Hosted::Object::Key::Id_Is_Valid;

use super::Row::Row;

/// Canonical `<Family>:<Id>` registry key.
pub fn Key(Row:&Row, Id:&str) -> String {

	Hosted::Object::Key::Key::New(Row.Family.As_Str(), Id).Text()
}

/// `<Dom_Prefix><Id>` DOM handle for the family.
pub fn Dom_ID(Row:&Row, Id:&str) -> String {

	format!("{}{}", Row.Dom_Prefix, Id)
}

/// Extracts the family id from a DOM handle, or `None` when malformed.
pub fn Parse_Dom_ID(Row:&Row, Dom_Handle:&str) -> Option<String> {

	let Id = Dom_Handle.strip_prefix(Row.Dom_Prefix)?;

	if !Validate_Id(Row, Id) {
		return None;
	}

	Some(Id.to_string())
}

/// Whether `Id` is a valid id for the family's shape.
pub fn Validate_Id(Row:&Row, Id:&str) -> bool {

	Id_Is_Valid(Id) && Row.Id_Shape.Allows(Id)
}

/// Whether `Dom_Handle` is exactly the family's DOM handle for `Id`.
pub fn Validate_Dom_Handle(Row:&Row, Id:&str, Dom_Handle:&str) -> bool {

	Validate_Id(Row, Id) && Dom_ID(Row, Id) == Dom_Handle
}

/// Whether `Prefix` is a non-empty ASCII DOM handle prefix.
pub fn Prefix_Is_Valid(Prefix:&str) -> bool {

	!Prefix.is_empty()

		&& Prefix.chars().all(|Character| {
			Character.is_ascii_alphanumeric()

				|| Character == '.'
				|| Character == '-'
				|| Character == '_'
				|| Character == ':'
		})
}
