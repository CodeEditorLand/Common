//! # Common::ObjectOwnership::Dom: stable keys and DOM handles derived from a family row
//!
//! ## Contract
//!
//! - `Key(Row, ID)`: canonical `<Family>:<ID>` registry key, identical to
//!   `Hosted::Object::Key::Key::Text`.
//! - `Dom_ID(Row, ID)`: `<Dom_Prefix><ID>` DOM handle for the family (for
//!   example `scm0`, `status.extensionMessage.foo`, `terminal-12`).
//! - `Parse_Dom_ID(Row, Handle)`: strips the family prefix and accepts the
//!   remainder only when `Validate_ID` accepts it.
//! - `Validate_ID(Row, ID)`: non-empty printable id text without path
//!   separators, matching the row's id shape.
//! - `Validate_Dom_Handle(Row, ID, Handle)`: `Handle` equals `Dom_ID(Row, ID)`.
//! - `Prefix_Is_Valid(Prefix)`: non-empty ASCII handle prefix.
//!
//! ## Limits
//!
//! - DOM handles are lexical conventions; the ledger records the association
//!   and audits observed handles; it does not query the DOM.

/// Canonical `<Family>:<ID>` registry key.
pub fn Key(Row: &Row, ID: &str) -> String {
	Hosted::Object::Key::Key::New(Row.Family.As_Str(), ID).Text()
}

/// `<Dom_Prefix><ID>` DOM handle for the family.
pub fn Dom_ID(Row: &Row, ID: &str) -> String {
	format!("{}{}", Row.Dom_Prefix, ID)
}

/// Extracts the family id from a DOM handle, or `None` when malformed.
pub fn Parse_Dom_ID(Row: &Row, Dom_Handle: &str) -> Option<String> {
	let ID = Dom_Handle.strip_prefix(Row.Dom_Prefix)?;

	if !Validate_ID(Row, ID) {
		return None;
	}

	Some(ID.to_string())
}

/// Whether `ID` is a valid id for the family's shape.
pub fn Validate_ID(Row: &Row, ID: &str) -> bool {
	ID_Is_Valid(ID) && Row.ID_Shape.Allows(ID)
}

/// Whether `Dom_Handle` is exactly the family's DOM handle for `ID`.
pub fn Validate_Dom_Handle(Row: &Row, ID: &str, Dom_Handle: &str) -> bool {
	Validate_ID(Row, ID) && Dom_ID(Row, ID) == Dom_Handle
}

/// Whether `Prefix` is a non-empty ASCII DOM handle prefix.
pub fn Prefix_Is_Valid(Prefix: &str) -> bool {
	!Prefix.is_empty()
		&& Prefix.chars().all(|Character| {
			Character.is_ascii_alphanumeric()
				|| Character == '.'
				|| Character == '-'
				|| Character == '_'
				|| Character == ':'
		})
}

use Hosted::Object::Key::ID_Is_Valid;

use super::Row::Row;
